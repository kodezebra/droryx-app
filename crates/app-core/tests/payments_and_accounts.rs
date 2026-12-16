//! Simple payments: flat discounts, installments, company house
//! accounts with FIFO lump-sum settlement and unallocated credit.
//! Service-level (in-memory host state), no HTTP needed.

use app_core::domain::accounts::{
    AccountPaymentInput, AccountPaymentResult, AccountSummary, BillingAccountInput,
};
use app_core::domain::billing::{
    DiscountInput, InvoiceDetail, PaymentInput, INV_PAID, INV_PARTIAL, INV_UNPAID,
};
use app_core::domain::clinical::{Encounter, QueueInput};
use app_core::domain::patients::{Patient, PatientInput};
use app_core::domain::pharmacy::{
    CreatePrescriptionInput, MedicineInput, PrescriptionItemInput, ReceiveStockInput,
};
use app_core::host;
use app_core::{AppState, ProductConfig};
use chrono::{Datelike, NaiveDate};
use lan_net::LanClient;
use rusqlite::params;
use uuid::Uuid;

const ACTOR: &str = "test-device";

fn state() -> AppState {
    host::build_state_in_memory(ProductConfig::droryx())
}

fn set_fee(state: &AppState, fee: i64) {
    let db = state.db.lock().unwrap();
    db.execute(
        "INSERT OR REPLACE INTO app_settings (key, value, updated_at) \
         VALUES ('consultation_fee_ugx', ?1, ?2)",
        params![fee.to_string(), chrono::Utc::now().to_rfc3339()],
    )
    .unwrap();
}

fn create_patient(state: &AppState, account: Option<Uuid>) -> Patient {
    state
        .clinic
        .patients
        .create(
            PatientInput {
                first_name: "Jane".into(),
                last_name: "Doe".into(),
                sex: "F".into(),
                billing_account_id: account,
                ..Default::default()
            },
            ACTOR,
            None,
        )
        .unwrap()
}

/// One visit + invoice priced purely by the consultation fee.
fn invoice_for_patient(state: &AppState, patient_id: Uuid, fee: i64) -> (Encounter, InvoiceDetail) {
    set_fee(state, fee);
    let entry = state
        .clinic
        .visits
        .create_queue_entry(
            QueueInput {
                patient_id,
                ..Default::default()
            },
            ACTOR,
        )
        .unwrap();
    let encounter = state.clinic.visits.start_queue(entry.id, ACTOR).unwrap();
    let detail = state
        .clinic
        .billing
        .ensure_invoice(encounter.id, ACTOR)
        .unwrap();
    assert_eq!(detail.invoice.subtotal, fee);
    (encounter, detail)
}

fn invoice(state: &AppState, fee: i64) -> (Encounter, InvoiceDetail) {
    let patient = create_patient(state, None);
    invoice_for_patient(state, patient.id, fee)
}

fn pay(state: &AppState, invoice_id: Uuid, amount: i64, method: &str) {
    state
        .clinic
        .billing
        .record_payment(
            invoice_id,
            PaymentInput {
                amount,
                payment_method: method.into(),
                reference_number: None,
            },
            ACTOR,
            Some(&Uuid::new_v4().to_string()),
        )
        .unwrap();
}

fn discount(
    state: &AppState,
    invoice_id: Uuid,
    amount: i64,
    reason: Option<&str>,
) -> InvoiceDetail {
    state
        .clinic
        .billing
        .apply_discount(
            invoice_id,
            DiscountInput {
                amount,
                reason: reason.map(str::to_string),
            },
            ACTOR,
        )
        .unwrap()
}

fn expected_month_end() -> String {
    let today = chrono::Local::now().date_naive();
    let (y, m) = if today.month() == 12 {
        (today.year() + 1, 1)
    } else {
        (today.year(), today.month() + 1)
    };
    (NaiveDate::from_ymd_opt(y, m, 1).unwrap() - chrono::Duration::days(1))
        .format("%Y-%m-%d")
        .to_string()
}

#[test]
fn flat_discount_bounds_and_completion() {
    let state = state();
    let (_, inv) = invoice(&state, 50_000);
    // Exceeding the subtotal is rejected.
    assert!(state
        .clinic
        .billing
        .apply_discount(
            inv.invoice.id,
            DiscountInput {
                amount: 50_001,
                reason: None,
            },
            ACTOR,
        )
        .is_err());
    let after = discount(&state, inv.invoice.id, 5_000, Some("Staff family"));
    assert_eq!(after.invoice.discount, 5_000);
    assert_eq!(
        after.invoice.discount_reason.as_deref(),
        Some("Staff family")
    );
    assert_eq!(after.invoice.total, 45_000);
    assert_eq!(after.balance, 45_000);

    // Discount completing a partial payment flips it to PAID.
    let (_, inv2) = invoice(&state, 100_000);
    pay(&state, inv2.invoice.id, 95_000, "MTN_MOMO");
    let mid = state.clinic.billing.get_invoice(inv2.invoice.id).unwrap();
    assert_eq!(mid.invoice.status, INV_PARTIAL);
    assert_eq!(mid.paid_total, 95_000);
    // One shilling too much would undercut what was paid.
    assert!(state
        .clinic
        .billing
        .apply_discount(
            inv2.invoice.id,
            DiscountInput {
                amount: 5_001,
                reason: None,
            },
            ACTOR,
        )
        .is_err());
    let done = discount(&state, inv2.invoice.id, 5_000, None);
    assert_eq!(done.invoice.total, 95_000);
    assert_eq!(done.balance, 0);
    assert_eq!(done.invoice.status, INV_PAID);
}

#[test]
fn full_discount_zero_total_is_paid() {
    let state = state();
    let (_, inv) = invoice(&state, 20_000);
    let done = discount(&state, inv.invoice.id, 20_000, Some("Free visit"));
    assert_eq!(done.invoice.total, 0);
    assert_eq!(done.balance, 0);
    assert_eq!(done.invoice.status, INV_PAID);
    // And no further edits on a settled invoice.
    assert!(state
        .clinic
        .billing
        .apply_discount(
            inv.invoice.id,
            DiscountInput {
                amount: 0,
                reason: None,
            },
            ACTOR,
        )
        .is_err());
}

#[test]
fn installments_track_balance() {
    let state = state();
    let (_, inv) = invoice(&state, 60_000);
    pay(&state, inv.invoice.id, 20_000, "CASH");
    let d = state.clinic.billing.get_invoice(inv.invoice.id).unwrap();
    assert_eq!(d.invoice.status, INV_PARTIAL);
    assert_eq!((d.paid_total, d.balance), (20_000, 40_000));
    pay(&state, inv.invoice.id, 15_000, "MTN_MOMO");
    let d = state.clinic.billing.get_invoice(inv.invoice.id).unwrap();
    assert_eq!((d.paid_total, d.balance), (35_000, 25_000));
    // Manual due date for the remainder.
    let d = state
        .clinic
        .billing
        .set_due_date(inv.invoice.id, Some("next Friday".into()), ACTOR)
        .is_err();
    assert!(d);
    let d = state
        .clinic
        .billing
        .set_due_date(inv.invoice.id, Some("31/12/2026".into()), ACTOR)
        .unwrap();
    assert_eq!(d.invoice.due_date.as_deref(), Some("2026-12-31"));
    pay(&state, inv.invoice.id, 25_000, "CASH");
    let d = state.clinic.billing.get_invoice(inv.invoice.id).unwrap();
    assert_eq!(d.invoice.status, INV_PAID);
    assert_eq!(d.balance, 0);
}

#[test]
fn discount_survives_later_dispensing() {
    let state = state();
    let (encounter, inv) = invoice(&state, 10_000);
    let inv = discount(&state, inv.invoice.id, 5_000, Some("Returning patient"));
    assert_eq!(inv.invoice.total, 5_000);

    let medicine = state
        .clinic
        .pharmacy
        .create_medicine(
            MedicineInput {
                code: "PCM500".into(),
                name: "Paracetamol".into(),
                unit: Some("tablet".into()),
                ..Default::default()
            },
            ACTOR,
        )
        .unwrap();
    state
        .clinic
        .pharmacy
        .receive_stock(
            ReceiveStockInput {
                medicine_id: medicine.id,
                batch_number: "B1".into(),
                expiry_date: "2027-01-01".into(),
                purchase_price: 100,
                selling_price: 2_000,
                quantity: 10,
            },
            ACTOR,
        )
        .unwrap();
    let rx = state
        .clinic
        .pharmacy
        .create_prescription(
            encounter.id,
            CreatePrescriptionInput {
                items: vec![PrescriptionItemInput {
                    medicine_id: medicine.id,
                    dose: "500mg".into(),
                    route: "Oral".into(),
                    frequency: "Twice daily".into(),
                    duration: "2 days".into(),
                    quantity: 2,
                    instructions: None,
                }],
            },
            ACTOR,
        )
        .unwrap();
    state
        .clinic
        .pharmacy
        .dispense(rx.id, None, ACTOR, Some("disp-1"))
        .unwrap();
    let d = state.clinic.billing.get_invoice(inv.invoice.id).unwrap();
    assert_eq!(d.invoice.subtotal, 14_000);
    assert_eq!(d.invoice.discount, 5_000);
    assert_eq!(d.invoice.total, 9_000);
    assert_eq!(d.balance, 9_000);
}

#[test]
fn company_month_end_fifo_and_idempotency() {
    let state = state();
    let account = state
        .clinic
        .accounts
        .create_account(
            BillingAccountInput {
                name: "Acme Ltd".into(),
                payment_terms: "MONTH_END".into(),
                ..Default::default()
            },
            ACTOR,
            None,
        )
        .unwrap();
    assert!(account.account_number.starts_with("ACC-"));

    let mut ids = Vec::new();
    for fee in [20_000, 30_000, 40_000] {
        let (_, inv) = invoice(&state, fee);
        let assigned = state
            .clinic
            .billing
            .assign_invoice_account(inv.invoice.id, Some(account.id), ACTOR)
            .unwrap();
        assert_eq!(assigned.invoice.billing_account_id, Some(account.id));
        assert_eq!(
            assigned.invoice.due_date.as_deref(),
            Some(expected_month_end().as_str())
        );
        ids.push(inv.invoice.id);
    }

    let result = state
        .clinic
        .accounts
        .record_account_payment(
            account.id,
            AccountPaymentInput {
                amount: 60_000,
                payment_method: "bank".into(),
                reference_number: Some("TXN9".into()),
            },
            ACTOR,
            Some("lump-1"),
        )
        .unwrap();
    assert_eq!(result.payment.payment_method, "BANK");
    // 20k + 30k settled in full, 10k into the third invoice.
    assert_eq!(result.allocations.len(), 3);
    assert_eq!(result.credit_remaining, 0);

    let d1 = state.clinic.billing.get_invoice(ids[0]).unwrap();
    let d2 = state.clinic.billing.get_invoice(ids[1]).unwrap();
    let d3 = state.clinic.billing.get_invoice(ids[2]).unwrap();
    assert_eq!(d1.invoice.status, INV_PAID);
    assert_eq!(d2.invoice.status, INV_PAID);
    assert_eq!(d3.invoice.status, INV_PARTIAL);
    assert_eq!((d3.paid_total, d3.balance), (10_000, 30_000));

    let summary = state.clinic.accounts.get_summary(account.id).unwrap();
    assert_eq!(summary.total_billed, 90_000);
    assert_eq!(summary.total_paid, 60_000);
    assert_eq!(summary.balance_owed, 30_000);
    assert_eq!(summary.unallocated_credit, 0);
    assert_eq!(summary.open_invoice_count, 1);

    // Replay: same receipt, no double allocation.
    let replay = state
        .clinic
        .accounts
        .record_account_payment(
            account.id,
            AccountPaymentInput {
                amount: 60_000,
                payment_method: "BANK".into(),
                reference_number: Some("TXN9".into()),
            },
            ACTOR,
            Some("lump-1"),
        )
        .unwrap();
    assert_eq!(replay.payment.id, result.payment.id);
    assert_eq!(replay.allocations.len(), 3);
    let d3 = state.clinic.billing.get_invoice(ids[2]).unwrap();
    assert_eq!(d3.balance, 30_000);

    // Statement for today sees all three visits.
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let rows = state
        .clinic
        .accounts
        .list_account_invoices(account.id, Some(&today), Some(&today))
        .unwrap();
    assert_eq!(rows.len(), 3);
    let tomorrow = (chrono::Local::now().date_naive() + chrono::Duration::days(1))
        .format("%Y-%m-%d")
        .to_string();
    let rows = state
        .clinic
        .accounts
        .list_account_invoices(account.id, Some(&tomorrow), Some(&tomorrow))
        .unwrap();
    assert!(rows.is_empty());
}

#[test]
fn custom_days_and_patient_default_account() {
    let state = state();
    let account = state
        .clinic
        .accounts
        .create_account(
            BillingAccountInput {
                name: "Zion School".into(),
                account_type: "SCHOOL".into(),
                payment_terms: "CUSTOM_DAYS".into(),
                terms_days: Some(14),
                ..Default::default()
            },
            ACTOR,
            None,
        )
        .unwrap();
    let patient = create_patient(&state, Some(account.id));
    let (_, inv) = invoice_for_patient(&state, patient.id, 25_000);
    assert_eq!(inv.invoice.billing_account_id, Some(account.id));
    let expected = (chrono::Local::now().date_naive() + chrono::Duration::days(14))
        .format("%Y-%m-%d")
        .to_string();
    assert_eq!(inv.invoice.due_date.as_deref(), Some(expected.as_str()));
}

#[test]
fn overpayment_credit_auto_applies_to_next_invoice() {
    let state = state();
    let account = state
        .clinic
        .accounts
        .create_account(
            BillingAccountInput {
                name: "Beta NGO".into(),
                account_type: "NGO".into(),
                ..Default::default()
            },
            ACTOR,
            None,
        )
        .unwrap();
    for fee in [40_000, 50_000] {
        let (_, inv) = invoice(&state, fee);
        state
            .clinic
            .billing
            .assign_invoice_account(inv.invoice.id, Some(account.id), ACTOR)
            .unwrap();
    }
    let result = state
        .clinic
        .accounts
        .record_account_payment(
            account.id,
            AccountPaymentInput {
                amount: 100_000,
                payment_method: "BANK".into(),
                reference_number: None,
            },
            ACTOR,
            None,
        )
        .unwrap();
    assert_eq!(result.credit_remaining, 10_000);
    let summary = state.clinic.accounts.get_summary(account.id).unwrap();
    assert_eq!(summary.balance_owed, 0);
    assert_eq!(summary.unallocated_credit, 10_000);

    // Next bill on the same account consumes the credit on assignment.
    let (_, inv3) = invoice(&state, 30_000);
    let assigned = state
        .clinic
        .billing
        .assign_invoice_account(inv3.invoice.id, Some(account.id), ACTOR)
        .unwrap();
    assert_eq!(assigned.invoice.status, INV_PARTIAL);
    assert_eq!((assigned.paid_total, assigned.balance), (10_000, 20_000));
    let summary = state.clinic.accounts.get_summary(account.id).unwrap();
    assert_eq!(summary.unallocated_credit, 0);
    assert_eq!(summary.balance_owed, 20_000);
}

#[test]
fn inactive_account_and_paid_invoice_guards() {
    let state = state();
    let mut input = BillingAccountInput {
        name: "Dormant Co".into(),
        ..Default::default()
    };
    let account = state
        .clinic
        .accounts
        .create_account(input.clone(), ACTOR, None)
        .unwrap();
    input.active = false;
    state
        .clinic
        .accounts
        .update_account(account.id, input, ACTOR)
        .unwrap();

    let (_, inv) = invoice(&state, 15_000);
    assert!(state
        .clinic
        .billing
        .assign_invoice_account(inv.invoice.id, Some(account.id), ACTOR)
        .is_err());
    assert!(state
        .clinic
        .accounts
        .record_account_payment(
            account.id,
            AccountPaymentInput {
                amount: 15_000,
                payment_method: "BANK".into(),
                reference_number: None,
            },
            ACTOR,
            None,
        )
        .is_err());
    // Linking a new patient to an inactive account is rejected too.
    assert!(state
        .clinic
        .patients
        .create(
            PatientInput {
                first_name: "Tom".into(),
                last_name: "Doe".into(),
                sex: "M".into(),
                billing_account_id: Some(account.id),
                ..Default::default()
            },
            ACTOR,
            None,
        )
        .is_err());

    // Paid invoices take no discount/account/due-date edits.
    pay(&state, inv.invoice.id, 15_000, "CASH");
    let active = state
        .clinic
        .accounts
        .create_account(
            BillingAccountInput {
                name: "Active Co".into(),
                ..Default::default()
            },
            ACTOR,
            None,
        )
        .unwrap();
    assert!(state
        .clinic
        .billing
        .assign_invoice_account(inv.invoice.id, Some(active.id), ACTOR)
        .is_err());
    assert!(state
        .clinic
        .billing
        .set_due_date(inv.invoice.id, Some("2026-12-31".into()), ACTOR)
        .is_err());
    let _ = inv.invoice.status == INV_UNPAID;
}

/// The new routes over real HTTP (pairing, serde, idempotency header):
/// discount → assign to company → lump-sum payment → summary.
#[tokio::test]
async fn http_discount_assign_and_lump_payment() {
    let state = state();
    let (_, inv) = invoice(&state, 30_000);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(host::serve_on_listener(listener, state.clone()));
    let base = format!("http://{addr}");

    let anon = LanClient::new(base.clone()).unwrap();
    let code = state.pairing.start().code;
    // Unpaired accounts list is denied.
    assert!(anon
        .get_json::<Vec<AccountSummary>>("/api/v1/accounts")
        .await
        .is_err());
    let pair = anon
        .pair(&code, &Uuid::new_v4().to_string(), "Cashier PC")
        .await
        .unwrap();
    let client = LanClient::new(base).unwrap().with_token(pair.token);
    // First-admin bootstrap + login so the session gate passes.
    let _: app_core::domain::users::AppUser = client
        .post_json(
            "/api/v1/auth/bootstrap-admin",
            &app_core::domain::users::CreateUserInput {
                staff_id: None,
                username: "owner".into(),
                credential: "ownerpass1".into(),
                role: "ADMIN".into(),
            },
            None,
        )
        .await
        .unwrap();
    let login: app_core::domain::users::LoginResult = client
        .post_json(
            "/api/v1/auth/login",
            &app_core::api::users::LoginInput {
                username: "owner".into(),
                credential: "ownerpass1".into(),
            },
            None,
        )
        .await
        .unwrap();
    let client = client.with_session_token(Some(login.token));

    // Flat discount over HTTP.
    let discounted: InvoiceDetail = client
        .post_json(
            &format!("/api/v1/invoices/{}/discount", inv.invoice.id),
            &DiscountInput {
                amount: 5_000,
                reason: Some("Promo".into()),
            },
            None,
        )
        .await
        .unwrap();
    assert_eq!(discounted.invoice.total, 25_000);
    assert_eq!(discounted.paid_total, 0);

    // Create the company and bill the invoice to it over HTTP.
    let account: app_core::domain::accounts::BillingAccount = client
        .post_json(
            "/api/v1/accounts",
            &BillingAccountInput {
                name: "Http Co".into(),
                ..Default::default()
            },
            Some("acct-http-1"),
        )
        .await
        .unwrap();
    let assigned: InvoiceDetail = client
        .post_json(
            &format!("/api/v1/invoices/{}/account", inv.invoice.id),
            &app_core::domain::billing::AssignAccountInput {
                billing_account_id: Some(account.id),
            },
            None,
        )
        .await
        .unwrap();
    assert_eq!(assigned.invoice.billing_account_id, Some(account.id));
    assert_eq!(
        assigned.invoice.due_date.as_deref(),
        Some(expected_month_end().as_str())
    );

    // Lump sum settles the discounted total; replay is a no-op.
    let paid: AccountPaymentResult = client
        .post_json(
            &format!("/api/v1/accounts/{}/payments", account.id),
            &AccountPaymentInput {
                amount: 25_000,
                payment_method: "BANK".into(),
                reference_number: Some("HTTP-TXN".into()),
            },
            Some("lump-http-1"),
        )
        .await
        .unwrap();
    assert_eq!(paid.allocations.len(), 1);
    let replay: AccountPaymentResult = client
        .post_json(
            &format!("/api/v1/accounts/{}/payments", account.id),
            &AccountPaymentInput {
                amount: 25_000,
                payment_method: "BANK".into(),
                reference_number: Some("HTTP-TXN".into()),
            },
            Some("lump-http-1"),
        )
        .await
        .unwrap();
    assert_eq!(replay.payment.id, paid.payment.id);

    let summaries: Vec<AccountSummary> = client.get_json("/api/v1/accounts").await.unwrap();
    assert_eq!(summaries.len(), 1);
    assert_eq!(summaries[0].balance_owed, 0);
    assert_eq!(summaries[0].total_paid, 25_000);

    let inv_after: InvoiceDetail = client
        .get_json(&format!("/api/v1/invoices/{}", inv.invoice.id))
        .await
        .unwrap();
    assert_eq!(inv_after.invoice.status, INV_PAID);

    server.abort();
}
