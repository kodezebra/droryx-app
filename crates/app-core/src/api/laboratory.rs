use crate::api::{idempotency_key, AppState};
use crate::domain::laboratory::*;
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
pub struct LabTestsQuery {
    pub q: Option<String>,
    pub category: Option<String>,
    pub active: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LabOrdersQuery {
    pub status: Option<String>,
    pub patient_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct PatientResultsQuery {
    pub verified_only: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TrendQuery {
    pub test_id: Uuid,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/lab-tests",
            get(list_lab_tests).post(create_lab_test),
        )
        .route(
            "/api/v1/lab-tests/{id}",
            get(get_lab_test).put(update_lab_test),
        )
        .route(
            "/api/v1/lab-orders",
            get(list_lab_orders).post(create_lab_order),
        )
        .route("/api/v1/lab-orders/{id}", get(get_lab_order))
        .route(
            "/api/v1/lab-orders/{id}/samples",
            axum::routing::post(record_sample),
        )
        .route(
            "/api/v1/lab-orders/{id}/results",
            axum::routing::post(enter_result),
        )
        .route(
            "/api/v1/lab-orders/{id}/verify",
            axum::routing::post(verify_order),
        )
        .route(
            "/api/v1/lab-results/{id}/amend",
            axum::routing::post(amend_result),
        )
        .route(
            "/api/v1/patients/{id}/lab-results",
            get(patient_lab_results),
        )
        .route(
            "/api/v1/patients/{id}/lab-results/trend",
            get(patient_lab_trend),
        )
}

async fn create_lab_test(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    Json(input): Json<LabTestInput>,
) -> Result<(StatusCode, Json<LabTestDetail>)> {
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .clinic
                .laboratory
                .create_test(input, &user.user_id.to_string())?,
        ),
    ))
}

async fn list_lab_tests(
    State(state): State<AppState>,
    __device: AuthedDevice,
    Extension(_user): Extension<CurrentUser>,
    Query(q): Query<LabTestsQuery>,
) -> Result<Json<Vec<LabTest>>> {
    let active_only = q.active.as_deref() != Some("false");
    Ok(Json(state.clinic.laboratory.list_tests(
        active_only,
        q.category.as_deref(),
        q.q.as_deref(),
    )?))
}

async fn update_lab_test(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    Json(input): Json<LabTestInput>,
) -> Result<Json<LabTestDetail>> {
    Ok(Json(state.clinic.laboratory.update_test(
        id,
        input,
        &user.user_id.to_string(),
    )?))
}

async fn get_lab_test(
    State(state): State<AppState>,
    __device: AuthedDevice,
    Extension(_user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<LabTestDetail>> {
    Ok(Json(state.clinic.laboratory.get_test(id)?))
}

async fn create_lab_order(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    headers: HeaderMap,
    Json(input): Json<CreateLabOrderInput>,
) -> Result<(StatusCode, Json<LabOrder>)> {
    let key = idempotency_key(&headers);
    Ok((
        StatusCode::CREATED,
        Json(state.clinic.laboratory.create_order(
            input,
            &user.user_id.to_string(),
            key.as_deref(),
        )?),
    ))
}

async fn list_lab_orders(
    State(state): State<AppState>,
    __device: AuthedDevice,
    Extension(_user): Extension<CurrentUser>,
    Query(q): Query<LabOrdersQuery>,
) -> Result<Json<Vec<LabOrderView>>> {
    Ok(Json(
        state
            .clinic
            .laboratory
            .list_orders(q.status.as_deref(), q.patient_id)?,
    ))
}

async fn get_lab_order(
    State(state): State<AppState>,
    __device: AuthedDevice,
    Extension(_user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<LabOrderView>> {
    Ok(Json(state.clinic.laboratory.get_view(id)?))
}

async fn record_sample(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    Json(input): Json<SampleInput>,
) -> Result<(StatusCode, Json<LabSample>)> {
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .clinic
                .laboratory
                .record_sample(id, input, &user.user_id.to_string())?,
        ),
    ))
}

async fn enter_result(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    Json(input): Json<ResultInput>,
) -> Result<(StatusCode, Json<LabResult>)> {
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .clinic
                .laboratory
                .enter_result(id, input, &user.user_id.to_string())?,
        ),
    ))
}

async fn verify_order(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<VerifyLabOrderInput>,
) -> Result<Json<LabOrderView>> {
    let key = idempotency_key(&headers);
    Ok(Json(state.clinic.laboratory.verify_order(
        id,
        input,
        &user.user_id.to_string(),
        key.as_deref(),
    )?))
}

async fn amend_result(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    Json(input): Json<AmendResultInput>,
) -> Result<Json<LabResult>> {
    Ok(Json(state.clinic.laboratory.amend_result(
        id,
        input,
        &user.user_id.to_string(),
    )?))
}

async fn patient_lab_results(
    State(state): State<AppState>,
    __device: AuthedDevice,
    Extension(_user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    Query(q): Query<PatientResultsQuery>,
) -> Result<Json<Vec<LabResult>>> {
    let verified_only = q.verified_only.as_deref() != Some("false");
    Ok(Json(
        state.clinic.laboratory.patient_results(id, verified_only)?,
    ))
}

async fn patient_lab_trend(
    State(state): State<AppState>,
    __device: AuthedDevice,
    Extension(_user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    Query(q): Query<TrendQuery>,
) -> Result<Json<Vec<LabResult>>> {
    Ok(Json(state.clinic.laboratory.trend(id, q.test_id)?))
}
