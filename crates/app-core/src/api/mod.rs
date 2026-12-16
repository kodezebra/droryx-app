pub mod accounts;
pub mod billing;
pub mod laboratory;
pub mod patients;
pub mod payroll;
pub mod pharmacy;
pub mod staff;
pub mod visits;

use crate::config::ProductConfig;
use crate::services::ClinicServices;
use axum::http::HeaderMap;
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

/// Shared `lan-net` endpoints plus this product's routes, one state.
pub fn build_router(state: AppState) -> Router {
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
        .with_state(state)
}
