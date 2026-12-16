//! End-to-end clinic workflow over real HTTP: register → queue →
//! vitals → consultation → prescription → dispense → invoice →
//! payment → close. Exercises pairing, numbering, FEFO stock moves,
//! idempotent payment/dispensing, and computed balances.

use app_core::api::users::LoginInput;
use app_core::domain::billing::{InvoiceDetail, Payment, PaymentInput, INV_PAID, INV_PARTIAL};
use app_core::domain::clinical::{
    ClinicalNote, ClinicalNoteInput, DashboardSummary, Diagnosis, DiagnosisInput, Encounter,
    QueueEntry, QueueInput, Vitals, VitalsInput, QUEUE_COMPLETED,
};
use app_core::domain::diagnosis_catalog::{DiagnosisCatalogueEntry, DiagnosisCatalogueInput};
use app_core::domain::numbering::valid_patient_number;
use app_core::domain::patients::{Patient, PatientInput};
use app_core::domain::pharmacy::{
    CreatePrescriptionInput, DispenseInput, DispenseResult, Medicine, MedicineInput, MedicineStock,
    Prescription, PrescriptionItemInput, ReceiveStockInput, StockBatch, RX_DISPENSED,
};
use app_core::domain::users::{AppUser, CreateUserInput, LoginResult};
use app_core::host;
use app_core::ProductConfig;
use lan_net::{LanClient, NetError};
use uuid::Uuid;

#[tokio::test]
async fn full_clinic_workflow_over_http() {
    let state = host::build_state_in_memory(ProductConfig::droryx());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(host::serve_on_listener(listener, state.clone()));
    let base = format!("http://{addr}");

    // Unpaired requests are denied; pairing unlocks the API.
    let anonymous = LanClient::new(base.clone()).unwrap();
    let probe = anonymous.get_json::<Vec<Patient>>("/api/v1/patients").await;
    // Unpaired: device auth rejects (401), or the session gate (403)
    // responds first — either way the API stays closed.
    assert!(
        matches!(
            probe,
            Err(NetError::Unauthorized) | Err(NetError::Remote { status: 403, .. })
        ),
        "{probe:?}"
    );
    let code = state.pairing.start().code;
    // NOTE: in-memory state shares one pairing service with the server.
    let pair = anonymous
        .pair(&code, &Uuid::new_v4().to_string(), "Reception PC")
        .await
        .unwrap();
    let client = LanClient::new(base).unwrap().with_token(pair.token);

    // First-run setup over HTTP: create the first administrator,
    // log in, and carry the session on every later request.
    let _: AppUser = client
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
    let login: LoginResult = client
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
    let client = client.with_session_token(Some(login.token));

    // Pharmacy catalogue + stock received before the patient arrives.
    let medicine: Medicine = client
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
    let batch: StockBatch = client
        .post_json(
            "/api/v1/stock-batches",
            &ReceiveStockInput {
                medicine_id: medicine.id,
                batch_number: "B1".into(),
                expiry_date: "2027-01-01".into(),
                purchase_price: 100,
                selling_price: 500,
                quantity: 10,
            },
            None,
        )
        .await
        .unwrap();
    assert_eq!(batch.quantity_remaining, 10);

    // Reception registers the patient (idempotent retry is safe).
    let patient_input = PatientInput {
        first_name: "Jane".into(),
        last_name: "Doe".into(),
        sex: "F".into(),
        blood_group: Some("O+".into()),
        allergies: Some("Penicillin".into()),
        phone: Some("0700000000".into()),
        ..Default::default()
    };
    let patient: Patient = client
        .post_json("/api/v1/patients", &patient_input, Some("reg-1"))
        .await
        .unwrap();
    assert!(
        valid_patient_number(&patient.patient_number),
        "bad patient number {}",
        patient.patient_number
    );
    let replay: Patient = client
        .post_json("/api/v1/patients", &patient_input, Some("reg-1"))
        .await
        .unwrap();
    assert_eq!(patient.id, replay.id);
    let found: Vec<Patient> = client
        .get_json_query("/api/v1/patients", &[("q", "Doe")])
        .await
        .unwrap();
    assert_eq!(found.len(), 1);

    // Walk-in queue → called → encounter started.
    let entry: QueueEntry = client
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
    // Adding again while active returns the same entry (no duplicate).
    let duplicate: QueueEntry = client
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
    assert_eq!(
        duplicate.id, entry.id,
        "active duplicate must return existing"
    );
    let called: QueueEntry = client
        .post_json::<_, ()>(&format!("/api/v1/queue/{}/call", entry.id), &(), None)
        .await
        .unwrap();
    assert_eq!(called.status, "CALLED");
    let encounter: Encounter = client
        .post_json::<_, ()>(&format!("/api/v1/queue/{}/start", entry.id), &(), None)
        .await
        .unwrap();
    assert!(
        encounter.encounter_number.starts_with("VS-"),
        "{}",
        encounter.encounter_number
    );

    // Nurse records vitals; nonsense vitals are rejected by the host.
    let vitals: Vitals = client
        .post_json(
            &format!("/api/v1/encounters/{}/vitals", encounter.id),
            &VitalsInput {
                temperature: Some(37.2),
                pulse: Some(80),
                pain_score: Some(3),
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    assert_eq!(vitals.encounter_id, encounter.id);
    let bad: Result<Vitals, _> = client
        .post_json(
            &format!("/api/v1/encounters/{}/vitals", encounter.id),
            &VitalsInput {
                pain_score: Some(99),
                ..Default::default()
            },
            None,
        )
        .await;
    assert!(bad.is_err(), "pain score 99 must be rejected");

    // Doctor: SOAP note (draft → signed) + diagnosis.
    let note: ClinicalNote = client
        .post_json(
            &format!("/api/v1/encounters/{}/notes", encounter.id),
            &ClinicalNoteInput {
                subjective: "Cough for 2 days".into(),
                objective: "Throat mildly red".into(),
                assessment: "Upper respiratory infection".into(),
                plan: "Paracetamol, review in 3 days".into(),
            },
            None,
        )
        .await
        .unwrap();
    let diagnosis: Diagnosis = client
        .post_json(
            &format!("/api/v1/encounters/{}/diagnoses", encounter.id),
            &DiagnosisInput {
                icd10_code: Some("j06.9".into()),
                description: "Acute upper respiratory infection".into(),
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    assert_eq!(diagnosis.icd10_code.as_deref(), Some("J06.9"));

    // Diagnosis catalogue: seeded search finds everyday terms, a
    // code-less diagnosis can be saved on the visit AND into the
    // reusable catalogue, and empty descriptions are rejected.
    let hits: Vec<DiagnosisCatalogueEntry> = client
        .get_json_query("/api/v1/diagnoses/catalogue", &[("q", "high bp")])
        .await
        .unwrap();
    assert_eq!(
        hits.first().and_then(|h| h.icd10_code.as_deref()),
        Some("I10"),
        "high bp must surface I10 first: {hits:?}"
    );
    let uncoded: Diagnosis = client
        .post_json(
            &format!("/api/v1/encounters/{}/diagnoses", encounter.id),
            &DiagnosisInput {
                description: "Atypical fungal nail change, code to confirm".into(),
                diagnosis_type: Some("SECONDARY".into()),
                save_to_catalogue: true,
                category: Some("Skin".into()),
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    assert_eq!(uncoded.icd10_code, None);
    let custom_id = uncoded.catalogue_id.expect("saved to catalogue");
    let found_custom: Vec<DiagnosisCatalogueEntry> = client
        .get_json_query("/api/v1/diagnoses/catalogue", &[("q", "atypical fungal")])
        .await
        .unwrap();
    assert!(found_custom
        .iter()
        .any(|e| e.id == custom_id && !e.is_seeded));
    let again: DiagnosisCatalogueEntry = client
        .post_json(
            "/api/v1/diagnoses/catalogue",
            &DiagnosisCatalogueInput {
                description: "Atypical fungal nail change, code to confirm".into(),
                category: "Skin".into(),
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    assert_eq!(again.id, custom_id, "duplicate custom entry must be reused");
    let empty: Result<Diagnosis, _> = client
        .post_json(
            &format!("/api/v1/encounters/{}/diagnoses", encounter.id),
            &DiagnosisInput::default(),
            None,
        )
        .await;
    assert!(empty.is_err(), "empty diagnosis must be rejected");
    let signed: ClinicalNote = client
        .post_json::<_, ()>(
            &format!("/api/v1/clinical-notes/{}/sign", note.id),
            &(),
            None,
        )
        .await
        .unwrap();
    assert_eq!(signed.status, "SIGNED");

    // Doctor prescribes; cashier opens the invoice before dispensing.
    let rx: Prescription = client
        .post_json(
            &format!("/api/v1/encounters/{}/prescriptions", encounter.id),
            &CreatePrescriptionInput {
                items: vec![PrescriptionItemInput {
                    medicine_id: medicine.id,
                    dose: "500mg".into(),
                    route: "Oral".into(),
                    frequency: "Twice daily".into(),
                    duration: "3 days".into(),
                    quantity: 4,
                    instructions: None,
                }],
            },
            None,
        )
        .await
        .unwrap();
    assert!(rx.prescription_number.starts_with("RX-"));
    let invoice: InvoiceDetail = client
        .post_json::<_, ()>(
            &format!("/api/v1/encounters/{}/invoice", encounter.id),
            &(),
            None,
        )
        .await
        .unwrap();
    assert!(invoice.invoice.invoice_number.starts_with("INV-"));
    assert_eq!(invoice.balance, 0);

    // Pharmacy dispenses (FEFO) — stock drops, invoice gains the charge.
    // Retry with the same key must not deduct twice.
    let result: DispenseResult = client
        .post_json(
            &format!("/api/v1/prescriptions/{}/dispense", rx.id),
            &DispenseInput::default(),
            Some("disp-1"),
        )
        .await
        .unwrap();
    assert_eq!(result.prescription.status, RX_DISPENSED);
    let replay: DispenseResult = client
        .post_json(
            &format!("/api/v1/prescriptions/{}/dispense", rx.id),
            &DispenseInput::default(),
            Some("disp-1"),
        )
        .await
        .unwrap();
    assert_eq!(result.record.id, replay.record.id);
    let second: Result<DispenseResult, _> = client
        .post_json(
            &format!("/api/v1/prescriptions/{}/dispense", rx.id),
            &DispenseInput::default(),
            None,
        )
        .await;
    assert!(second.is_err(), "double dispense without key must fail");

    let stock: Vec<MedicineStock> = client
        .get_json_query("/api/v1/medicines", &[("active", "true")])
        .await
        .unwrap();
    assert_eq!(stock.len(), 1);
    assert_eq!(stock[0].quantity_remaining, 6, "10 received - 4 dispensed");

    let invoice: InvoiceDetail = client
        .get_json(&format!("/api/v1/invoices/{}", invoice.invoice.id))
        .await
        .unwrap();
    assert_eq!(invoice.items.len(), 1);
    assert_eq!(invoice.balance, 2000, "4 tablets at 500 UGX");

    // Cashier: partial MoMo payment (idempotent), then cash settles it.
    let payment: Payment = client
        .post_json(
            &format!("/api/v1/invoices/{}/payments", invoice.invoice.id),
            &PaymentInput {
                amount: 1200,
                payment_method: "MTN_MOMO".into(),
                reference_number: Some("TXN1".into()),
            },
            Some("pay-1"),
        )
        .await
        .unwrap();
    assert!(payment.receipt_number.starts_with("RCP-"));
    let replay: Payment = client
        .post_json(
            &format!("/api/v1/invoices/{}/payments", invoice.invoice.id),
            &PaymentInput {
                amount: 1200,
                payment_method: "MTN_MOMO".into(),
                reference_number: Some("TXN1".into()),
            },
            Some("pay-1"),
        )
        .await
        .unwrap();
    assert_eq!(payment.id, replay.id);

    let invoice: InvoiceDetail = client
        .get_json(&format!("/api/v1/invoices/{}", invoice.invoice.id))
        .await
        .unwrap();
    assert_eq!(invoice.invoice.status, INV_PARTIAL);
    assert_eq!(invoice.balance, 800);

    let overpay: Result<Payment, _> = client
        .post_json(
            &format!("/api/v1/invoices/{}/payments", invoice.invoice.id),
            &PaymentInput {
                amount: 1000,
                payment_method: "CASH".into(),
                reference_number: None,
            },
            None,
        )
        .await;
    assert!(overpay.is_err(), "overpayment must be rejected");

    let _settled: Payment = client
        .post_json(
            &format!("/api/v1/invoices/{}/payments", invoice.invoice.id),
            &PaymentInput {
                amount: 800,
                payment_method: "CASH".into(),
                reference_number: None,
            },
            Some("pay-2"),
        )
        .await
        .unwrap();
    let invoice: InvoiceDetail = client
        .get_json(&format!("/api/v1/invoices/{}", invoice.invoice.id))
        .await
        .unwrap();
    assert_eq!(invoice.invoice.status, INV_PAID);
    assert_eq!(invoice.balance, 0);

    // Close the encounter; queue completes; dashboard is clean.
    let closed: Encounter = client
        .post_json::<_, ()>(
            &format!("/api/v1/encounters/{}/close", encounter.id),
            &(),
            None,
        )
        .await
        .unwrap();
    assert_eq!(closed.status, "CLOSED");
    let queue: Vec<app_core::domain::clinical::QueueEntryView> =
        client.get_json("/api/v1/queue").await.unwrap();
    assert_eq!(queue.len(), 1);
    assert_eq!(queue[0].entry.status, QUEUE_COMPLETED);

    let dashboard: DashboardSummary = client.get_json("/api/v1/dashboard").await.unwrap();
    assert_eq!(dashboard.encounters_today, 1);
    assert_eq!(dashboard.pending_prescriptions, 0);
    assert_eq!(dashboard.unpaid_invoices, 0);
    assert_eq!(dashboard.outstanding_ugx, 0);

    // After completion the patient may queue again the same day —
    // and that new active entry is again duplicate-protected.
    let second_entry: QueueEntry = client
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
    assert_ne!(second_entry.id, entry.id);
    assert_eq!(second_entry.status, "WAITING");
    let second_duplicate: QueueEntry = client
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
    assert_eq!(second_duplicate.id, second_entry.id);

    server.abort();
}
