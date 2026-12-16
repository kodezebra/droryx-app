use crate::api::{idempotency_key, AppState};
use crate::domain::patients::{Patient, PatientInput};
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
        .route("/api/v1/patients", get(list).post(create))
        .route("/api/v1/patients/{id}", get(get_one).put(update))
}

async fn list(
    State(state): State<AppState>,
    __device: AuthedDevice,
    Extension(_user): Extension<CurrentUser>,
    Query(query): Query<ListQuery>,
) -> Result<Json<Vec<Patient>>> {
    Ok(Json(state.clinic.patients.list(query.q.as_deref())?))
}

async fn create(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    headers: HeaderMap,
    Json(input): Json<PatientInput>,
) -> Result<(StatusCode, Json<Patient>)> {
    let key = idempotency_key(&headers);
    let patient = state
        .clinic
        .patients
        .create(input, &user.user_id.to_string(), key.as_deref())?;
    Ok((StatusCode::CREATED, Json(patient)))
}

async fn get_one(
    State(state): State<AppState>,
    __device: AuthedDevice,
    Extension(_user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<Patient>> {
    Ok(Json(state.clinic.patients.get(id)?))
}

async fn update(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    Json(input): Json<PatientInput>,
) -> Result<Json<Patient>> {
    Ok(Json(state.clinic.patients.update(
        id,
        input,
        &user.user_id.to_string(),
    )?))
}
