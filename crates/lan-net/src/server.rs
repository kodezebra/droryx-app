use crate::config::LanConfig;
use crate::pairing::PairStartInfo;
use crate::pairing::{hash_token, new_token, PairingService};
use crate::protocol::{
    DeviceView, ErrorBody, HealthInfo, OkResponse, PairRequest, PairResponse, PROTOCOL_VERSION,
};
use crate::registry;
use crate::{NetError, Result};
use axum::extract::{ConnectInfo, FromRequestParts, Path, State};
use axum::http::{header, request::Parts, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use rusqlite::Connection;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

/// implemented by the product's axum state. `lan-net` handlers are
/// generic over this trait, so products mount them next to their own
/// routes with a single shared state type.
/// Device id synthesized for loopback callers when a state opts in
/// via [`LanState::trust_loopback`]. Only this device may start
/// pairing (`POST /api/v1/pair/start`) or use loopback admin data.
pub const HOST_LOCAL_DEVICE_ID: &str = "host-local";

pub trait LanState: Clone + Send + Sync + 'static {
    fn lan_config(&self) -> &LanConfig;
    fn host_id(&self) -> &str;
    fn host_name(&self) -> &str;
    fn pairing(&self) -> &Arc<PairingService>;
    fn lan_db(&self) -> &Arc<Mutex<Connection>>;
    /// Trust loopback peers as the local device without a Bearer
    /// token. For a host whose own UI/console runs on the same
    /// machine; the DB and token files are already readable by
    /// that same OS user. Default false (strict token auth).
    fn trust_loopback(&self) -> bool {
        false
    }
}

/// Authenticated paired device, extracted from the Bearer token.
/// Use as a handler argument to protect product routes.
#[derive(Clone, Debug)]
pub struct AuthedDevice {
    pub device_id: String,
}

type ApiError = (StatusCode, Json<ErrorBody>);

fn error(status: StatusCode, message: impl Into<String>) -> ApiError {
    (status, Json(ErrorBody::new(message)))
}

impl<S> FromRequestParts<S> for AuthedDevice
where
    S: LanState,
{
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> std::result::Result<Self, ApiError> {
        if state.trust_loopback() {
            if let Some(ConnectInfo(addr)) = parts.extensions.get::<ConnectInfo<SocketAddr>>() {
                if addr.ip().is_loopback() {
                    return Ok(Self {
                        device_id: HOST_LOCAL_DEVICE_ID.to_string(),
                    });
                }
            }
        }
        let header_value = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .ok_or_else(|| error(StatusCode::UNAUTHORIZED, "missing device token"))?;
        let token_hash = hash_token(header_value);
        let db = state.lan_db().lock().expect("db lock poisoned");
        let device = registry::device_by_token_hash(&db, &token_hash)
            .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "internal error"))?
            .ok_or_else(|| error(StatusCode::UNAUTHORIZED, "invalid device token"))?;
        let _ = registry::touch_device(&db, &device.id, &Utc::now().to_rfc3339());
        Ok(Self {
            device_id: device.id,
        })
    }
}

fn health_info<S: LanState>(state: &S) -> HealthInfo {
    HealthInfo {
        app_id: state.lan_config().app_id.clone(),
        display_name: state.lan_config().display_name.clone(),
        protocol_version: PROTOCOL_VERSION,
        host_id: state.host_id().to_string(),
        host_name: state.host_name().to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

async fn health<S: LanState>(State(state): State<S>) -> Json<HealthInfo> {
    Json(health_info(&state))
}

/// Start a pairing session. Only the host's own loopback UI/console
/// may do this (synthesized `host-local` device) — a paired remote
/// device must never be able to mint codes for new devices.
async fn pair_start<S: LanState>(
    State(state): State<S>,
    device: AuthedDevice,
) -> std::result::Result<Json<PairStartInfo>, ApiError> {
    if device.device_id != HOST_LOCAL_DEVICE_ID {
        return Err(error(
            StatusCode::FORBIDDEN,
            "pairing can only be started on the host computer",
        ));
    }
    Ok(Json(state.pairing().start()))
}

async fn pair_complete<S: LanState>(
    State(state): State<S>,
    Json(request): Json<PairRequest>,
) -> std::result::Result<Json<PairResponse>, ApiError> {
    let device_name = crate::pairing::sanitize_device_name(&request.device_name);
    if device_name.is_empty() || device_name.chars().count() > 64 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "device name required (max 64 chars)",
        ));
    }
    if uuid::Uuid::parse_str(request.device_id.trim()).is_err() {
        return Err(error(StatusCode::BAD_REQUEST, "invalid device id"));
    }
    state
        .pairing()
        .verify(&request.code)
        .map_err(|e| error(StatusCode::UNAUTHORIZED, e.to_string()))?;
    let token = new_token();
    {
        let db = state.lan_db().lock().expect("db lock poisoned");
        registry::register_device(
            &db,
            request.device_id.trim(),
            &device_name,
            &hash_token(&token),
            &Utc::now().to_rfc3339(),
        )
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "internal error"))?;
    }
    tracing::info!("device paired: {}", request.device_id.trim());
    Ok(Json(PairResponse {
        device_id: request.device_id.trim().to_string(),
        token,
    }))
}

async fn list_devices<S: LanState>(
    State(state): State<S>,
    _device: AuthedDevice,
) -> std::result::Result<Json<Vec<DeviceView>>, ApiError> {
    let db = state.lan_db().lock().expect("db lock poisoned");
    let devices = registry::list_devices(&db)
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "internal error"))?;
    Ok(Json(devices))
}

async fn revoke_device<S: LanState>(
    State(state): State<S>,
    _device: AuthedDevice,
    Path(device_id): Path<String>,
) -> std::result::Result<Json<OkResponse>, ApiError> {
    let db = state.lan_db().lock().expect("db lock poisoned");
    registry::revoke_device(&db, &device_id, &Utc::now().to_rfc3339())
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "internal error"))?;
    Ok(Json(OkResponse::yes()))
}

/// Internal endpoints every product gets. Merge with product routes:
/// `lan_net::server::routes().merge(product_routes).with_state(state)`.
pub fn routes<S>() -> Router<S>
where
    S: LanState,
{
    Router::new()
        .route("/api/v1/health", get(health::<S>))
        .route("/api/v1/info", get(health::<S>))
        .route("/api/v1/pair/start", post(pair_start::<S>))
        .route("/api/v1/pair/complete", post(pair_complete::<S>))
        .route("/api/v1/devices", get(list_devices::<S>))
        .route("/api/v1/devices/{id}/revoke", post(revoke_device::<S>))
}

pub async fn serve(router: Router, addr: SocketAddr) -> Result<()> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    serve_on(listener, router).await
}

pub async fn serve_on(listener: tokio::net::TcpListener, router: Router) -> Result<()> {
    serve_on_with_shutdown(listener, router, std::future::pending::<()>()).await
}

/// Serve until `shutdown` resolves, then drain (`with_graceful_shutdown`).
/// Peer addresses are exposed via `ConnectInfo` (loopback trust).
pub async fn serve_on_with_shutdown(
    listener: tokio::net::TcpListener,
    router: Router,
    shutdown: impl std::future::Future<Output = ()> + Send + 'static,
) -> Result<()> {
    tracing::info!("listening on {}", listener.local_addr()?);
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown)
    .await
    .map_err(|e| NetError::Io(std::io::Error::other(e.to_string())))
}
