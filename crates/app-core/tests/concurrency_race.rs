//! Concurrency race drill: two paired stations act on the same
//! prescription / invoice at the same moment. Exactly one dispense
//! and one payment may win; stock and balance must stay consistent
//! (host mutex + status guards + idempotency counters).

use app_core::api::users::LoginInput;
use app_core::domain::billing::{InvoiceDetail, Payment, PaymentInput, INV_PAID};
use app_core::domain::clinical::{Encounter, QueueEntry, QueueInput};
use app_core::domain::patients::{Patient, PatientInput};
use app_core::domain::pharmacy::{
    CreatePrescriptionInput, DispenseInput, DispenseResult, Medicine, MedicineInput, MedicineStock,
    Prescription, PrescriptionItemInput, ReceiveStockInput, StockBatch, RX_DISPENSED,
};
use app_core::domain::users::{AppUser, CreateUserInput, LoginResult};
use app_core::host;
use app_core::ProductConfig;
use lan_net::LanClient;
use uuid::Uuid;

#[tokio::test]
async fn simultaneous_dispense_and_payment_exactly_one_wins() {
    let state = host::build_state_in_memory(ProductConfig::droryx());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(host::serve_on_listener(listener, state.clone()));
    let base = format!("http://{addr}");

    async fn pair(base: &str, state: &app_core::AppState, name: &str) -> LanClient {
        let code = state.pairing.start().code;
        let anon = LanClient::new(base.to_string()).unwrap();
        let pair = anon
            .pair(&code, &Uuid::new_v4().to_string(), name)
            .await
            .unwrap();
        LanClient::new(base.to_string())
            .unwrap()
            .with_token(pair.token)
    }
    let client_a = pair(&base, &state, "Pharmacy PC").await;
    let client_b = pair(&base, &state, "Cashier PC").await;
    // First-admin bootstrap + login; both stations carry the session.
    let _: AppUser = client_a
        .post_json(
            "/api/v1/auth/bootstrap-admin",
            &CreateUserInput {
                staff_id: None,
                username: "owner".into(),
                credential: "ownerpass1".into(),
                role: "ADMIN".into(),
            },
            None,
        )
        .await
        .unwrap();
    let login: LoginResult = client_a
        .post_json(
            "/api/v1/auth/login",
            &LoginInput {
                username: "owner".into(),
                credential: "ownerpass1".into(),
            },
            None,
        )
        .await
        .unwrap();
    let client_a = client_a.with_session_token(Some(login.token.clone()));
    let client_b = client_b.with_session_token(Some(login.token));

    // Catalogue + stock of 4.
    let medicine: Medicine = client_a
        .post_json(
            "/api/v1/medicines",
            &MedicineInput {
                code: "PCM500".into(),
                name: "Paracetamol".into(),
                unit: Some("tablet".into()),
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    let _: StockBatch = client_a
        .post_json(
            "/api/v1/stock-batches",
            &ReceiveStockInput {
                medicine_id: medicine.id,
                batch_number: "B1".into(),
                expiry_date: "2027-01-01".into(),
                purchase_price: 100,
                selling_price: 500,
                quantity: 4,
            },
            None,
        )
        .await
        .unwrap();

    // Patient → visit → prescription of 4 → invoice opened.
    let patient: Patient = client_a
        .post_json(
            "/api/v1/patients",
            &PatientInput {
                first_name: "Jane".into(),
                last_name: "Doe".into(),
                sex: "F".into(),
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    let entry: QueueEntry = client_a
        .post_json(
            "/api/v1/queue",
            &QueueInput {
                patient_id: patient.id,
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    let encounter: Encounter = client_a
        .post_json::<_, ()>(&format!("/api/v1/queue/{}/start", entry.id), &(), None)
        .await
        .unwrap();
    let rx: Prescription = client_a
        .post_json(
            &format!("/api/v1/encounters/{}/prescriptions", encounter.id),
            &CreatePrescriptionInput {
                items: vec![PrescriptionItemInput {
                    medicine_id: medicine.id,
                    dose: "500mg".into(),
                    route: "Oral".into(),
                    frequency: "Twice daily".into(),
                    duration: "2 days".into(),
                    quantity: 4,
                    instructions: None,
                }],
            },
            None,
        )
        .await
        .unwrap();
    let invoice: InvoiceDetail = client_a
        .post_json::<_, ()>(
            &format!("/api/v1/encounters/{}/invoice", encounter.id),
            &(),
            None,
        )
        .await
        .unwrap();

    // Race 1: both stations dispense the same prescription now.
    let url = format!("/api/v1/prescriptions/{}/dispense", rx.id);
    let dispense_body = DispenseInput::default();
    let (first, second) = tokio::join!(
        client_a.post_json::<DispenseResult, _>(&url, &dispense_body, Some("race-a")),
        client_b.post_json::<DispenseResult, _>(&url, &dispense_body, Some("race-b")),
    );
    let wins = [&first, &second].iter().filter(|r| r.is_ok()).count();
    assert_eq!(
        wins, 1,
        "exactly one dispense may win: {first:?} / {second:?}"
    );
    let winner = if first.is_ok() { &first } else { &second }
        .as_ref()
        .unwrap();
    assert_eq!(winner.prescription.status, RX_DISPENSED);

    let stock: Vec<MedicineStock> = client_a
        .get_json_query("/api/v1/medicines", &[("active", "true")])
        .await
        .unwrap();
    assert_eq!(
        stock[0].quantity_remaining, 0,
        "stock deducted exactly once"
    );

    let invoice: InvoiceDetail = client_a
        .get_json(&format!("/api/v1/invoices/{}", invoice.invoice.id))
        .await
        .unwrap();
    assert_eq!(invoice.balance, 2000, "charged exactly once");
    assert_eq!(invoice.items.len(), 1);

    // Race 2: both stations take the full payment at once.
    let pay_url = format!("/api/v1/invoices/{}/payments", invoice.invoice.id);
    let payment = PaymentInput {
        amount: 2000,
        payment_method: "CASH".into(),
        reference_number: None,
    };
    let (first, second) = tokio::join!(
        client_a.post_json::<Payment, _>(&pay_url, &payment, Some("pay-race-a")),
        client_b.post_json::<Payment, _>(&pay_url, &payment, Some("pay-race-b")),
    );
    let wins = [&first, &second].iter().filter(|r| r.is_ok()).count();
    assert_eq!(
        wins, 1,
        "exactly one payment may win: {first:?} / {second:?}"
    );

    let invoice: InvoiceDetail = client_b
        .get_json(&format!("/api/v1/invoices/{}", invoice.invoice.id))
        .await
        .unwrap();
    assert_eq!(invoice.invoice.status, INV_PAID);
    assert_eq!(invoice.balance, 0);
    assert_eq!(invoice.payments.len(), 1, "money recorded exactly once");

    server.abort();
}
