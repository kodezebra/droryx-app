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
use axum::extract::{Request, State};
use axum::http::HeaderMap;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Router;
use lan_net::config::LanConfig;
use lan_net::pairing::PairingService;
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
}

/// Paths that never need an app session: pairing/health (device
/// layer) and the login endpoints themselves.
fn is_open_path(path: &str) -> bool {
    matches!(
        path,
        "/api/v1/health"
            | "/api/v1/info"
            | "/api/v1/auth/status"
            | "/api/v1/auth/users"
            | "/api/v1/auth/login"
            | "/api/v1/auth/bootstrap-admin"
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

/// Shared `lan-net` endpoints plus this product's routes, one state.
pub fn build_router(state: AppState) -> Router {
    let session_layer = axum::middleware::from_fn_with_state(state.clone(), require_session);
    Router::new()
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
}
