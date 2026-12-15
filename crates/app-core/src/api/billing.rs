use crate::api::{idempotency_key, AppState};
use crate::domain::billing::*;
use crate::error::Result;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use lan_net::server::AuthedDevice;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct InvoicesQuery {
    pub status: Option<String>,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/encounters/{id}/invoice",
            axum::routing::post(ensure_invoice),
        )
        .route("/api/v1/invoices", get(list_invoices))
        .route("/api/v1/invoices/{id}", get(get_invoice))
        .route(
            "/api/v1/invoices/{id}/payments",
            axum::routing::post(record_payment),
        )
}

async fn ensure_invoice(
    State(state): State<AppState>,
    device: AuthedDevice,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<InvoiceDetail>)> {
    Ok((
        StatusCode::CREATED,
        Json(state.clinic.billing.ensure_invoice(id, &device.device_id)?),
    ))
}

async fn list_invoices(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Query(q): Query<InvoicesQuery>,
) -> Result<Json<Vec<Invoice>>> {
    Ok(Json(
        state.clinic.billing.list_invoices(q.status.as_deref())?,
    ))
}

async fn get_invoice(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Path(id): Path<Uuid>,
) -> Result<Json<InvoiceDetail>> {
    Ok(Json(state.clinic.billing.get_invoice(id)?))
}

async fn record_payment(
    State(state): State<AppState>,
    device: AuthedDevice,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<PaymentInput>,
) -> Result<(StatusCode, Json<Payment>)> {
    let key = idempotency_key(&headers);
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .clinic
                .billing
                .record_payment(id, input, &device.device_id, key.as_deref())?,
        ),
    ))
}
