use crate::api::{idempotency_key, AppState};
use crate::domain::staff::{StaffInput, StaffMember};
use crate::domain::users::CurrentUser;
use crate::error::Result;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::Extension;
use axum::{Json, Router};
use lan_net::server::AuthedDevice;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub q: Option<String>,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/staff", get(list).post(create))
        .route("/api/v1/staff/{id}", get(get_one).put(update))
}

async fn list(
    State(state): State<AppState>,
    __device: AuthedDevice,
    Extension(_user): Extension<CurrentUser>,
    Query(query): Query<ListQuery>,
) -> Result<Json<Vec<StaffMember>>> {
    Ok(Json(state.clinic.staff.list(query.q.as_deref())?))
}

async fn create(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    headers: HeaderMap,
    Json(input): Json<StaffInput>,
) -> Result<(StatusCode, Json<StaffMember>)> {
    let key = idempotency_key(&headers);
    let member = state
        .clinic
        .staff
        .create(input, &user.user_id.to_string(), key.as_deref())?;
    Ok((StatusCode::CREATED, Json(member)))
}

async fn get_one(
    State(state): State<AppState>,
    __device: AuthedDevice,
    Extension(_user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<StaffMember>> {
    Ok(Json(state.clinic.staff.get(id)?))
}

async fn update(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    Json(input): Json<StaffInput>,
) -> Result<Json<StaffMember>> {
    Ok(Json(state.clinic.staff.update(
        id,
        input,
        &user.user_id.to_string(),
    )?))
}
