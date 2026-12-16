//! Staff-directory halves of `ClinicAdapter` (Local services on the
//! host, HTTP via `lan-net` on a client — same pattern as
//! `adapter_accounts.rs`). Update uses PUT, mirroring patients.

use super::adapter::ClinicAdapter;
use app_core::domain::staff::{StaffInput, StaffMember};
use tokio::runtime::Runtime;
use uuid::Uuid;

impl ClinicAdapter {
    pub fn list_staff(&self, rt: &Runtime) -> Result<Vec<StaffMember>, String> {
        match self {
            Self::Local(s) => s.staff.list(None).map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json("/api/v1/staff"))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn create_staff(
        &self,
        rt: &Runtime,
        input: StaffInput,
        key: Option<&str>,
    ) -> Result<StaffMember, String> {
        match self {
            Self::Local(s) => s
                .staff
                .create(input, &s.actor, key)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json("/api/v1/staff", &input, key))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn update_staff(
        &self,
        rt: &Runtime,
        id: Uuid,
        input: StaffInput,
    ) -> Result<StaffMember, String> {
        match self {
            Self::Local(s) => s
                .staff
                .update(id, input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.put_json(&format!("/api/v1/staff/{id}"), &input))
                .map_err(|e| e.to_string()),
        }
    }
}
