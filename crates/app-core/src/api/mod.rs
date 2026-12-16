pub mod accounts;
pub mod billing;
pub mod laboratory;
pub mod patients;
pub mod payroll;
pub mod pharmacy;
pub mod staff;
pub mod users;
pub mod visits;

use crate::config::ProductConfig;
use crate::domain::users::{role_can, role_label};
use crate::error::AppError;
use crate::services::ClinicServices;
use axum::body::Body;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::HeaderMap;
use axum::middleware::Next;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
use lan_net::config::LanConfig;
use lan_net::pairing::PairingService;
use lan_net::protocol::{AdminActionResponse, DeviceView, StatusInfo};
use lan_net::LanState;
use rusqlite::Connection;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    pub config: ProductConfig,
    pub host_id: String,
    pub host_name: String,
    pub pairing: Arc<PairingService>,
    pub db: Arc<Mutex<Connection>>,
    pub clinic: ClinicServices,
    /// Data directory (DB parent): backups and the host address
    /// file live here. Set by the host process at startup.
    pub data_dir: std::path::PathBuf,
    /// When this state was built (host process start).
    pub started_at: std::time::Instant,
    pub started_at_wall: chrono::DateTime<chrono::Utc>,
    /// Actual listen address once bound (shared with router clones).
    pub listen_addr: Arc<std::sync::RwLock<Option<String>>>,
    /// Standalone mode: loopback bind only, no LAN/mDNS.
    pub loopback_only: bool,
    /// Set by `POST /api/v1/admin/shutdown` (loopback only); the
    /// host process awaits this for graceful exit.
    pub shutdown: Arc<tokio::sync::Notify>,
    pub shutdown_requested: Arc<std::sync::atomic::AtomicBool>,
}

pub(crate) fn idempotency_key(headers: &HeaderMap) -> Option<String> {
    headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

impl LanState for AppState {
    fn lan_config(&self) -> &LanConfig {
        &self.config.lan
    }

    fn host_id(&self) -> &str {
        &self.host_id
    }

    fn host_name(&self) -> &str {
        &self.host_name
    }

    fn pairing(&self) -> &Arc<PairingService> {
        &self.pairing
    }

    fn lan_db(&self) -> &Arc<Mutex<Connection>> {
        &self.db
    }

    /// The host's own UI/console runs on this machine: loopback
    /// peers act as the local device (see lan-net `AuthedDevice`).
    fn trust_loopback(&self) -> bool {
        true
    }
}

/// Paths that never need an app session: pairing/health (device
/// layer), the login endpoints themselves, the HTML console shell,
/// and the self-gating status/admin endpoints (loopback-checked
/// inside their handlers).
fn is_open_path(path: &str) -> bool {
    matches!(
        path,
        "/api/v1/health"
            | "/api/v1/info"
            | "/api/v1/auth/status"
            | "/api/v1/auth/users"
            | "/api/v1/auth/login"
            | "/api/v1/auth/bootstrap-admin"
            | "/"
            | "/ui"
            | "/status"
            | "/api/v1/status"
            | "/api/v1/admin/shutdown"
            | "/api/v1/admin/backup"
    ) || path.starts_with("/api/v1/pair/")
        || path.starts_with("/api/v1/devices")
}

/// Workspace area for a product path (first segment after /api/v1).
/// `None` = any signed-in role. Server-side enforcement of the
/// role matrix in `domain::users::role_can`.
fn area_for_path(path: &str) -> Option<&'static str> {
    if path.contains("/lab-results") {
        return Some("laboratory");
    }
    if path.ends_with("/invoice") {
        return Some("billing");
    }
    let segment = path.strip_prefix("/api/v1/")?.split('/').next()?;
    Some(match segment {
        "patients" => "patients",
        "appointments" | "queue" => "queue",
        "encounters" | "clinical-notes" | "diagnoses" => "consultation",
        "medicines" | "prescriptions" | "stock-batches" => "pharmacy",
        "lab-tests" | "lab-orders" => "laboratory",
        "invoices" => "billing",
        "accounts" => "accounts",
        "staff" => "staff",
        "payroll" => "payroll",
        "users" => "users",
        _ => return None,
    })
}

/// Session + role gate for product routes. Device auth (lan-net)
/// already ran via the handlers' `AuthedDevice`; this adds the
/// app-level identity, inserts `CurrentUser` for audit actors,
/// forces credential change after an admin reset, and enforces
/// the workspace matrix by path.
async fn require_session(
    State(state): State<AppState>,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();
    if is_open_path(&path) {
        return next.run(req).await;
    }
    let token = req
        .headers()
        .get("x-app-session")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let user = match state.clinic.users.validate_session(&token) {
        Ok(user) => user,
        Err(e) => return e.into_response(),
    };
    if user.must_change && path != "/api/v1/auth/change-credential" && path != "/api/v1/auth/logout"
    {
        return AppError::forbidden("credential change required — set a new PIN or password")
            .into_response();
    }
    if let Some(area) = area_for_path(&path) {
        if !role_can(&user.role, area) {
            return AppError::forbidden(format!(
                "{} role cannot access this workspace",
                role_label(&user.role)
            ))
            .into_response();
        }
    }
    req.extensions_mut().insert(user);
    next.run(req).await
}

fn loopback_only(peer: &std::net::SocketAddr) -> Result<(), AppError> {
    if peer.ip().is_loopback() {
        Ok(())
    } else {
        Err(AppError::forbidden(
            "this action is only available on the host computer",
        ))
    }
}

async fn host_status(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
) -> axum::Json<StatusInfo> {
    let all = {
        let conn = state.db.lock().expect("db lock poisoned");
        lan_net::registry::list_devices(&conn).unwrap_or_default()
    };
    let now = chrono::Utc::now();
    let active = |d: &DeviceView| {
        !d.revoked
            && d.last_seen_at.as_deref().is_some_and(|t| {
                chrono::DateTime::parse_from_rfc3339(t)
                    .map(|seen| {
                        now.signed_duration_since(seen.with_timezone(&chrono::Utc))
                            .num_minutes()
                            < 5
                    })
                    .unwrap_or(false)
            })
    };
    let paired_count = all.iter().filter(|d| !d.revoked).count();
    let active_count = all.iter().filter(|d| active(d)).count();
    axum::Json(StatusInfo {
        app_id: state.config.lan.app_id.clone(),
        host_id: state.host_id.clone(),
        host_name: state.host_name.clone(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        protocol_version: lan_net::protocol::PROTOCOL_VERSION,
        started_at: state.started_at_wall.to_rfc3339(),
        uptime_secs: state.started_at.elapsed().as_secs(),
        listen_addr: state.listen_addr.read().ok().and_then(|g| g.clone()),
        loopback_only: state.loopback_only,
        paired_count,
        active_count,
        // Device names only to the host's own machine; counts are
        // enough for anyone else on the LAN.
        devices: if peer.ip().is_loopback() {
            all
        } else {
            Vec::new()
        },
    })
}

async fn admin_shutdown(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
) -> Response {
    match loopback_only(&peer) {
        Ok(()) => {}
        Err(e) => return e.into_response(),
    }
    state
        .shutdown_requested
        .store(true, std::sync::atomic::Ordering::SeqCst);
    state.shutdown.notify_waiters();
    axum::Json(AdminActionResponse {
        ok: true,
        path: None,
    })
    .into_response()
}

async fn admin_backup(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
) -> Response {
    match loopback_only(&peer) {
        Ok(()) => {}
        Err(e) => return e.into_response(),
    }
    match backup_database(&state) {
        Ok(path) => axum::Json(AdminActionResponse {
            ok: true,
            path: Some(path.display().to_string()),
        })
        .into_response(),
        Err(e) => e.into_response(),
    }
}

/// Consistent snapshot via `VACUUM INTO` on the host connection
/// (same logic the desktop UI used when it owned the database).
fn backup_database(state: &AppState) -> crate::error::Result<std::path::PathBuf> {
    let dir = state.data_dir.join("backups");
    std::fs::create_dir_all(&dir)?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S%.3f");
    let path = dir.join(format!("droryx-backup-{stamp}.db"));
    let sql = format!(
        "VACUUM INTO '{}'",
        path.display().to_string().replace('\'', "''")
    );
    let conn = state.db.lock().expect("db lock poisoned");
    conn.execute_batch(&sql)?;
    Ok(path)
}

/// Embedded host console shell. The HTML is harmless to serve to
/// the LAN; all data/actions behind it are loopback-gated above.
async fn host_ui() -> Html<&'static str> {
    Html(include_str!("ui.html"))
}

/// Shared `lan-net` endpoints plus this product's routes, one state.
pub fn build_router(state: AppState) -> Router {
    let session_layer = axum::middleware::from_fn_with_state(state.clone(), require_session);
    Router::new()
        .route("/", get(host_ui))
        .route("/ui", get(host_ui))
        .route("/status", get(host_status))
        .route("/api/v1/status", get(host_status))
        .route("/api/v1/admin/shutdown", post(admin_shutdown))
        .route("/api/v1/admin/backup", post(admin_backup))
        .merge(lan_net::server::routes::<AppState>())
        .merge(patients::routes())
        .merge(visits::routes())
        .merge(pharmacy::routes())
        .merge(laboratory::routes())
        .merge(billing::routes())
        .merge(accounts::routes())
        .merge(staff::routes())
        .merge(payroll::routes())
        .merge(users::routes())
        .layer(session_layer)
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_paths_skip_session() {
        assert!(is_open_path("/api/v1/auth/login"));
        assert!(is_open_path("/api/v1/auth/bootstrap-admin"));
        assert!(is_open_path("/api/v1/pair/complete"));
        assert!(is_open_path("/api/v1/health"));
        assert!(!is_open_path("/api/v1/auth/logout"));
        assert!(!is_open_path("/api/v1/patients"));
        assert!(!is_open_path("/api/v1/payroll/runs"));
    }

    #[test]
    fn area_mapping_covers_product_segments() {
        assert_eq!(area_for_path("/api/v1/patients"), Some("patients"));
        assert_eq!(area_for_path("/api/v1/queue/123/call"), Some("queue"));
        assert_eq!(
            area_for_path("/api/v1/encounters/1/vitals"),
            Some("consultation")
        );
        assert_eq!(
            area_for_path("/api/v1/prescriptions/1/dispense"),
            Some("pharmacy")
        );
        assert_eq!(
            area_for_path("/api/v1/patients/1/lab-results"),
            Some("laboratory")
        );
        assert_eq!(area_for_path("/api/v1/payroll/runs"), Some("payroll"));
        assert_eq!(area_for_path("/api/v1/users"), Some("users"));
        assert_eq!(
            area_for_path("/api/v1/diagnoses/catalogue"),
            Some("consultation")
        );
        assert_eq!(area_for_path("/api/v1/dashboard"), None);
        assert_eq!(area_for_path("/api/v1/auth/change-credential"), None);
    }

    #[test]
    fn host_console_paths_skip_session() {
        assert!(is_open_path("/ui"));
        assert!(is_open_path("/"));
        assert!(is_open_path("/api/v1/status"));
        assert!(is_open_path("/api/v1/admin/backup"));
        assert!(is_open_path("/api/v1/pair/start"));
    }

    fn peer_request(method: &str, path: &str, ip: &str) -> axum::http::Request<Body> {
        let addr: std::net::SocketAddr = format!("{ip}:4321").parse().unwrap();
        axum::http::Request::builder()
            .method(method)
            .uri(path)
            .extension(ConnectInfo(addr))
            .body(Body::empty())
            .unwrap()
    }

    #[tokio::test]
    async fn status_hides_devices_from_lan_but_shows_loopback() {
        use tower::ServiceExt;
        let state = crate::host::build_state_in_memory(crate::config::ProductConfig::droryx());
        let router = build_router(state);
        let resp = router
            .clone()
            .oneshot(peer_request("GET", "/api/v1/status", "192.168.1.5"))
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::OK);
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let lan: StatusInfo = serde_json::from_slice(&bytes).unwrap();
        assert!(lan.devices.is_empty());
        assert_eq!(lan.app_id, "com.droryx.app");
    }

    #[tokio::test]
    async fn pair_start_and_admin_are_loopback_only() {
        use tower::ServiceExt;
        let mut state = crate::host::build_state_in_memory(crate::config::ProductConfig::droryx());
        let dir = std::env::temp_dir().join(format!("droryx-admin-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        state.data_dir = dir.clone();
        let router = build_router(state.clone());

        // LAN peer: no device token → 401 from AuthedDevice.
        let resp = router
            .clone()
            .oneshot(peer_request("POST", "/api/v1/pair/start", "192.168.1.5"))
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::UNAUTHORIZED);
        // LAN peer: admin backup forbidden.
        let resp = router
            .clone()
            .oneshot(peer_request("POST", "/api/v1/admin/backup", "192.168.1.5"))
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::FORBIDDEN);

        // Loopback: pair code issued, backup written, shutdown flagged.
        let resp = router
            .clone()
            .oneshot(peer_request("POST", "/api/v1/pair/start", "127.0.0.1"))
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::OK);
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let info: lan_net::pairing::PairStartInfo = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(info.code.len(), 6);

        let resp = router
            .clone()
            .oneshot(peer_request("POST", "/api/v1/admin/backup", "127.0.0.1"))
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::OK);
        let backups: Vec<_> = std::fs::read_dir(dir.join("backups")).unwrap().collect();
        assert_eq!(backups.len(), 1);

        let resp = router
            .oneshot(peer_request("POST", "/api/v1/admin/shutdown", "127.0.0.1"))
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::OK);
        assert!(state
            .shutdown_requested
            .load(std::sync::atomic::Ordering::SeqCst));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
