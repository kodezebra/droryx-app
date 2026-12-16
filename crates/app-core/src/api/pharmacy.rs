use crate::api::{idempotency_key, AppState};
use crate::domain::pharmacy::*;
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
pub struct MedicinesQuery {
    pub active: Option<String>,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/medicines",
            get(list_medicines).post(create_medicine),
        )
        .route("/api/v1/stock-batches", axum::routing::post(receive_stock))
        .route(
            "/api/v1/encounters/{id}/prescriptions",
            axum::routing::post(create_prescription),
        )
        .route("/api/v1/prescriptions", get(list_pending))
        .route("/api/v1/prescriptions/{id}", get(get_prescription))
        .route(
            "/api/v1/prescriptions/{id}/dispense",
            axum::routing::post(dispense),
        )
}

async fn create_medicine(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    Json(input): Json<MedicineInput>,
) -> Result<(StatusCode, Json<Medicine>)> {
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .clinic
                .pharmacy
                .create_medicine(input, &user.user_id.to_string())?,
        ),
    ))
}

async fn list_medicines(
    State(state): State<AppState>,
    __device: AuthedDevice,
    Extension(_user): Extension<CurrentUser>,
    Query(q): Query<MedicinesQuery>,
) -> Result<Json<Vec<MedicineStock>>> {
    let active_only = q.active.as_deref() != Some("false");
    Ok(Json(state.clinic.pharmacy.list_medicines(active_only)?))
}

async fn receive_stock(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    Json(input): Json<ReceiveStockInput>,
) -> Result<(StatusCode, Json<StockBatch>)> {
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .clinic
                .pharmacy
                .receive_stock(input, &user.user_id.to_string())?,
        ),
    ))
}

async fn create_prescription(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    Json(input): Json<CreatePrescriptionInput>,
) -> Result<(StatusCode, Json<Prescription>)> {
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .clinic
                .pharmacy
                .create_prescription(id, input, &user.user_id.to_string())?,
        ),
    ))
}

async fn list_pending(
    State(state): State<AppState>,
    __device: AuthedDevice,
    Extension(_user): Extension<CurrentUser>,
) -> Result<Json<Vec<PrescriptionView>>> {
    Ok(Json(state.clinic.pharmacy.list_pending()?))
}

async fn get_prescription(
    State(state): State<AppState>,
    __device: AuthedDevice,
    Extension(_user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<PrescriptionView>> {
    Ok(Json(state.clinic.pharmacy.get_view(id)?))
}

async fn dispense(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<DispenseInput>,
) -> Result<Json<DispenseResult>> {
    let key = idempotency_key(&headers);
    let input = if input.items.is_empty() {
        None
    } else {
        Some(input)
    };
    Ok(Json(state.clinic.pharmacy.dispense(
        id,
        input,
        &user.user_id.to_string(),
        key.as_deref(),
    )?))
}
