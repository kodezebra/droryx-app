use crate::api::AppState;
use crate::domain::users::{
    AppUser, CreateUserInput, CurrentUser, LoginResult, PublicUser, ROLE_ADMIN,
};
use crate::error::{AppError, Result};
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use lan_net::server::AuthedDevice;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize)]
pub struct LoginInput {
    pub username: String,
    pub credential: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AuthStatus {
    pub needs_setup: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ChangeCredentialInput {
    pub current: String,
    pub new_credential: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ResetCredentialInput {
    pub credential: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ActiveInput {
    pub active: bool,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/auth/status", get(status))
        .route("/api/v1/auth/users", get(public_users))
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/bootstrap-admin", post(bootstrap_admin))
        .route("/api/v1/auth/logout", post(logout))
        .route("/api/v1/auth/change-credential", post(change_credential))
        .route("/api/v1/users", get(list_users).post(create_user))
        .route("/api/v1/users/{id}/credential", post(reset_credential))
        .route("/api/v1/users/{id}/active", post(set_active))
}

fn session_token(headers: &HeaderMap) -> Result<String> {
    headers
        .get("x-app-session")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .ok_or_else(|| AppError::forbidden("session expired or invalid — please log in again"))
}

async fn status(State(state): State<AppState>, _device: AuthedDevice) -> Result<Json<AuthStatus>> {
    Ok(Json(AuthStatus {
        needs_setup: state.clinic.users.needs_setup()?,
    }))
}

async fn public_users(
    State(state): State<AppState>,
    _device: AuthedDevice,
) -> Result<Json<Vec<PublicUser>>> {
    Ok(Json(state.clinic.users.list_public_users()?))
}

async fn login(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Json(input): Json<LoginInput>,
) -> Result<Json<LoginResult>> {
    Ok(Json(
        state
            .clinic
            .users
            .login(&input.username, &input.credential)?,
    ))
}

async fn bootstrap_admin(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Json(input): Json<CreateUserInput>,
) -> Result<(StatusCode, Json<AppUser>)> {
    let mut input = input;
    if input.role.trim().is_empty() {
        input.role = ROLE_ADMIN.to_string();
    }
    let user = state.clinic.users.bootstrap_admin(input)?;
    Ok((StatusCode::CREATED, Json(user)))
}

async fn logout(
    State(state): State<AppState>,
    _device: AuthedDevice,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>> {
    state.clinic.users.logout(&session_token(&headers)?)?;
    Ok(Json(serde_json::json!({})))
}

async fn change_credential(
    State(state): State<AppState>,
    _device: AuthedDevice,
    headers: HeaderMap,
    Extension(_user): Extension<CurrentUser>,
    Json(input): Json<ChangeCredentialInput>,
) -> Result<Json<CurrentUser>> {
    let updated = state.clinic.users.change_own_credential(
        &session_token(&headers)?,
        &input.current,
        &input.new_credential,
    )?;
    Ok(Json(updated))
}

async fn list_users(
    State(state): State<AppState>,
    _device: AuthedDevice,
) -> Result<Json<Vec<AppUser>>> {
    Ok(Json(state.clinic.users.list_users()?))
}

async fn create_user(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    Json(input): Json<CreateUserInput>,
) -> Result<(StatusCode, Json<AppUser>)> {
    let created = state
        .clinic
        .users
        .create_user(&user.user_id.to_string().to_string(), input)?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn reset_credential(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    Json(input): Json<ResetCredentialInput>,
) -> Result<Json<AppUser>> {
    let updated = state.clinic.users.reset_credential(
        &user.user_id.to_string().to_string(),
        id,
        &input.credential,
    )?;
    Ok(Json(updated))
}

async fn set_active(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    Json(input): Json<ActiveInput>,
) -> Result<Json<AppUser>> {
    let updated =
        state
            .clinic
            .users
            .set_active(&user.user_id.to_string().to_string(), id, input.active)?;
    Ok(Json(updated))
}
