//! Product core: clinic domain + database + services + HTTP API.
//! See `docs/clinic-plan.md` for the product plan and decisions.

pub mod api;
pub mod config;
pub mod db;
pub mod domain;
pub mod error;
pub mod host;
pub mod services;

pub use api::AppState;
pub use config::ProductConfig;
pub use error::{AppError, Result};
