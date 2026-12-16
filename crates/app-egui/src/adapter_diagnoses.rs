//! Diagnosis catalogue half of `ClinicAdapter` (see `adapter.rs`
//! for the transport pattern and `adapter_lab.rs` for the exemplar).

use super::adapter::ClinicAdapter;
use app_core::domain::diagnosis_catalog::DiagnosisCatalogueEntry;
use tokio::runtime::Runtime;

impl ClinicAdapter {
    /// The full active catalogue (a few hundred rows — one fetch,
    /// then instant client-side search while consulting).
    pub fn list_diagnosis_catalogue(
        &self,
        rt: &Runtime,
    ) -> Result<Vec<DiagnosisCatalogueEntry>, String> {
        match self {
            Self::Local(s) => s
                .clinical
                .list_diagnosis_catalogue()
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json_query("/api/v1/diagnoses/catalogue", &[("limit", "2000")]))
                .map_err(|e| e.to_string()),
        }
    }
}
