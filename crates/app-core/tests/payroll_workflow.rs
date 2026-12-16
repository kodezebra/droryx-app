//! Simple monthly payroll: preview math, one finalized run per
//! month with frozen snapshots, inactive staff excluded, staff
//! without a salary skipped. Service-level (in-memory), no HTTP.

use app_core::domain::payroll::calculate;
use app_core::domain::staff::StaffInput;
use app_core::host;
use app_core::{AppState, ProductConfig};

const ACTOR: &str = "test-device";

fn state() -> AppState {
    host::build_state_in_memory(ProductConfig::droryx())
}

fn add_staff(state: &AppState, name: &str, department: &str, status: &str, gross: i64) {
    state
        .clinic
        .staff
        .create(
            StaffInput {
                full_name: name.into(),
                department: department.into(),
                status: status.into(),
                monthly_gross_ugx: gross,
                ..Default::default()
            },
            ACTOR,
            None,
        )
        .unwrap();
}

#[test]
fn preview_finalize_and_snapshot_rules() {
    let state = state();
    add_staff(&state, "Jane Doe", "NURSE", "ACTIVE", 1_000_000);
    add_staff(&state, "John Otis", "RECEPTION", "ON_LEAVE", 200_000);
    add_staff(&state, "Left Person", "BILLING", "INACTIVE", 500_000);
    add_staff(&state, "No Salary", "LABORATORY", "ACTIVE", 0);

    let preview = state.clinic.payroll.preview("2026-12").unwrap();
    // Inactive excluded entirely; no-salary shown but not payable.
    assert_eq!(preview.items.len(), 3);
    let skipped = preview.items.iter().find(|i| !i.payable).unwrap();
    assert_eq!(skipped.staff_name, "No Salary");
    // Totals = Jane (1M gross) + John (200k gross).
    let jane = calculate(1_000_000);
    let john = calculate(200_000);
    assert_eq!(preview.total_gross_ugx, 1_200_000);
    assert_eq!(preview.total_paye_ugx, jane.paye_ugx + john.paye_ugx);
    assert_eq!(
        preview.total_nssf_employee_ugx,
        jane.nssf_employee_ugx + john.nssf_employee_ugx
    );
    assert_eq!(
        preview.total_nssf_employer_ugx,
        jane.nssf_employer_ugx + john.nssf_employer_ugx
    );
    assert_eq!(preview.total_net_ugx, jane.net_ugx + john.net_ugx);

    let detail = state.clinic.payroll.finalize("2026-12", ACTOR).unwrap();
    assert_eq!(detail.items.len(), 2);
    assert_eq!(detail.run.total_net_ugx, preview.total_net_ugx);
    assert_eq!(detail.run.total_paye_ugx, preview.total_paye_ugx);

    // One run per month.
    assert!(state.clinic.payroll.finalize("2026-12", ACTOR).is_err());
    assert!(state.clinic.payroll.preview("2026-13").is_err());

    // Editing a salary afterwards never rewrites the frozen run.
    let jane_id = detail.items[0].staff_id;
    let mut raised = StaffInput {
        full_name: "Jane Doe".into(),
        department: "NURSE".into(),
        monthly_gross_ugx: 5_000_000,
        ..Default::default()
    };
    raised.status = "ACTIVE".into();
    state.clinic.staff.update(jane_id, raised, ACTOR).unwrap();
    let stored = state.clinic.payroll.get_run(detail.run.id).unwrap();
    assert_eq!(stored.run.total_gross_ugx, 1_200_000);
    assert_eq!(
        stored.items.iter().map(|i| i.gross_ugx).sum::<i64>(),
        1_200_000
    );

    // Past runs list shows the month with its PAYE/NSSF totals.
    let runs = state.clinic.payroll.list_runs().unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].period, "2026-12");
}

#[test]
fn negative_salary_rejected_at_staff_save() {
    let state = state();
    let result = state.clinic.staff.create(
        StaffInput {
            full_name: "Bad Pay".into(),
            department: "NURSE".into(),
            monthly_gross_ugx: -1,
            ..Default::default()
        },
        ACTOR,
        None,
    );
    assert!(result.is_err());
}
