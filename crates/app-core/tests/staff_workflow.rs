//! Simple staff directory: create (idempotent), search, and the
//! lifecycle rule that leaving is a status change — never a delete.
//! Service-level (in-memory host state), no HTTP needed.

use app_core::domain::staff::{StaffInput, STATUS_ACTIVE};
use app_core::host;
use app_core::{AppState, ProductConfig};
use uuid::Uuid;

const ACTOR: &str = "test-device";

fn state() -> AppState {
    host::build_state_in_memory(ProductConfig::droryx())
}

fn input(name: &str, department: &str) -> StaffInput {
    StaffInput {
        full_name: name.into(),
        department: department.into(),
        ..Default::default()
    }
}

#[test]
fn create_defaults_active_and_update_inactivates_without_delete() {
    let state = state();
    let key = Uuid::new_v4().to_string();
    let member = state
        .clinic
        .staff
        .create(input(" Jane Doe ", "nurse"), ACTOR, Some(&key))
        .unwrap();
    assert_eq!(member.full_name, "Jane Doe");
    assert_eq!(member.department, "NURSE");
    assert_eq!(member.status, STATUS_ACTIVE);

    // Idempotent retry returns the same record, not a duplicate.
    let again = state
        .clinic
        .staff
        .create(input("Jane Doe", "NURSE"), ACTOR, Some(&key))
        .unwrap();
    assert_eq!(again.id, member.id);
    assert_eq!(state.clinic.staff.list(None).unwrap().len(), 1);

    // Leaving = status change; the record stays retrievable.
    let mut leaving = input("Jane Doe", "NURSE");
    leaving.status = "INACTIVE".into();
    let exited = state
        .clinic
        .staff
        .update(member.id, leaving, ACTOR)
        .unwrap();
    assert_eq!(exited.status, "INACTIVE");
    assert_eq!(
        state.clinic.staff.get(member.id).unwrap().status,
        "INACTIVE"
    );

    // Search finds staff by name fragment; inactive stays in the full list.
    let found = state.clinic.staff.list(Some("jane")).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, member.id);
}

#[test]
fn invalid_staff_input_rejected() {
    let state = state();
    assert!(state
        .clinic
        .staff
        .create(input("  ", "NURSE"), ACTOR, None)
        .is_err());
    assert!(state
        .clinic
        .staff
        .create(input("Jane Doe", "SECURITY"), ACTOR, None)
        .is_err());
    assert!(state.clinic.staff.list(None).unwrap().is_empty());
}
