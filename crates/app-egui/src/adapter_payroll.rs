//! Payroll halves of `ClinicAdapter` (Local services on the host,
//! HTTP via `lan-net` on a client — same pattern as accounts).
//! Preview is calculate-only; finalize locks the month.

use super::adapter::ClinicAdapter;
use app_core::api::payroll::RunInput;
use app_core::domain::payroll::{PayrollPreview, PayrollRun, PayrollRunDetail};
use tokio::runtime::Runtime;
use uuid::Uuid;

impl ClinicAdapter {
    pub fn preview_payroll(&self, rt: &Runtime, period: &str) -> Result<PayrollPreview, String> {
        match self {
            Self::Local(s) => s.payroll.preview(period).map_err(|e| e.to_string()),
            Self::Remote(c) => {
                let query = vec![("period", period)];
                rt.block_on(c.get_json_query("/api/v1/payroll/preview", &query))
                    .map_err(|e| e.to_string())
            }
        }
    }

    pub fn finalize_payroll(&self, rt: &Runtime, period: &str) -> Result<PayrollRunDetail, String> {
        let input = RunInput {
            period: period.to_string(),
        };
        match self {
            Self::Local(s) => s
                .payroll
                .finalize(period, super::adapter::ACTOR)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json("/api/v1/payroll/runs", &input, None))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn list_payroll_runs(&self, rt: &Runtime) -> Result<Vec<PayrollRun>, String> {
        match self {
            Self::Local(s) => s.payroll.list_runs().map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json("/api/v1/payroll/runs"))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn get_payroll_run(&self, rt: &Runtime, id: Uuid) -> Result<PayrollRunDetail, String> {
        match self {
            Self::Local(s) => s.payroll.get_run(id).map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json(&format!("/api/v1/payroll/runs/{id}")))
                .map_err(|e| e.to_string()),
        }
    }
}
