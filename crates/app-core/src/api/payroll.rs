use crate::api::AppState;
use crate::domain::payroll::{PayrollPreview, PayrollRun, PayrollRunDetail};
use crate::error::Result;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use lan_net::server::AuthedDevice;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct PreviewQuery {
    pub period: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RunInput {
    pub period: String,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/payroll/preview", get(preview))
        .route("/api/v1/payroll/runs", get(list_runs).post(finalize))
        .route("/api/v1/payroll/runs/{id}", get(get_run))
}

async fn preview(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Query(query): Query<PreviewQuery>,
) -> Result<Json<PayrollPreview>> {
    Ok(Json(state.clinic.payroll.preview(&query.period)?))
}

async fn finalize(
    State(state): State<AppState>,
    device: AuthedDevice,
    Json(input): Json<RunInput>,
) -> Result<(StatusCode, Json<PayrollRunDetail>)> {
    let detail = state
        .clinic
        .payroll
        .finalize(&input.period, &device.device_id)?;
    Ok((StatusCode::CREATED, Json(detail)))
}

async fn list_runs(
    State(state): State<AppState>,
    _device: AuthedDevice,
) -> Result<Json<Vec<PayrollRun>>> {
    Ok(Json(state.clinic.payroll.list_runs()?))
}

async fn get_run(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Path(id): Path<Uuid>,
) -> Result<Json<PayrollRunDetail>> {
    Ok(Json(state.clinic.payroll.get_run(id)?))
}
