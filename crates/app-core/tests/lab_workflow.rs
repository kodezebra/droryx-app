//! Laboratory workflow over real HTTP: seeded catalogue from the
//! paper request form, a custom LOINC-less test, order -> sample ->
//! results -> verify -> invoice charge, and result amendment.

use app_core::domain::billing::InvoiceDetail;
use app_core::domain::clinical::{DashboardSummary, Encounter, QueueEntry, QueueInput};
use app_core::domain::laboratory::{
    AmendResultInput, CreateLabOrderInput, LabOrder, LabOrderView, LabResult, LabSample, LabTest,
    LabTestDetail, LabTestInput, ResultInput, SampleInput, VerifyLabOrderInput, ORDER_COMPLETED,
    RESULT_VERIFIED,
};
use app_core::domain::patients::{Patient, PatientInput};
use app_core::host;
use app_core::{AppState, ProductConfig};
use lan_net::{LanClient, NetError};
use uuid::Uuid;

async fn start() -> (
    AppState,
    String,
    tokio::task::JoinHandle<std::result::Result<(), NetError>>,
) {
    let state = host::build_state_in_memory(ProductConfig::droryx());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(host::serve_on_listener(listener, state.clone()));
    (state, format!("http://{addr}"), server)
}

async fn pair(base: &str, state: &AppState, name: &str) -> LanClient {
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

async fn make_encounter(client: &LanClient) -> (Patient, Encounter) {
    let patient: Patient = client
        .post_json(
            "/api/v1/patients",
            &PatientInput {
                first_name: "Aisha".into(),
                last_name: "Namono".into(),
                sex: "F".into(),
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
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
    let _called: QueueEntry = client
        .post_json::<_, ()>(&format!("/api/v1/queue/{}/call", entry.id), &(), None)
        .await
        .unwrap();
    let encounter: Encounter = client
        .post_json::<_, ()>(&format!("/api/v1/queue/{}/start", entry.id), &(), None)
        .await
        .unwrap();
    (patient, encounter)
}

async fn find_test(client: &LanClient, display_name: &str) -> LabTest {
    let found: Vec<LabTest> = client
        .get_json_query("/api/v1/lab-tests", &[("q", display_name)])
        .await
        .unwrap();
    found
        .into_iter()
        .find(|t| t.display_name == display_name)
        .unwrap_or_else(|| panic!("seeded test '{display_name}' not found"))
}

#[tokio::test]
async fn full_lab_workflow_over_http() {
    let (state, base, server) = start().await;
    let anon = LanClient::new(base.clone()).unwrap();
    assert!(matches!(
        anon.get_json::<Vec<LabTest>>("/api/v1/lab-tests").await,
        Err(NetError::Unauthorized)
    ));
    let client = pair(&base, &state, "Lab PC").await;

    // Seeded catalogue from the paper form: sections, tubes,
    // synonym search ("blood slide" finds the malaria smear).
    let all: Vec<LabTest> = client.get_json("/api/v1/lab-tests").await.unwrap();
    assert!(all.len() > 60, "seeded catalogue too small: {}", all.len());
    let malaria = find_test(&client, "Malaria Parasite (Thick Smear)").await;
    assert_eq!(malaria.local_code, "LAB-MALARIA");
    assert_eq!(malaria.category, "Hematology");
    assert_eq!(malaria.tube_type.as_deref(), Some("EDTA - Purple Top"));
    let by_synonym: Vec<LabTest> = client
        .get_json_query("/api/v1/lab-tests", &[("q", "blood slide")])
        .await
        .unwrap();
    assert!(by_synonym.iter().any(|t| t.id == malaria.id));
    let cbc: LabTestDetail = client
        .get_json(&format!(
            "/api/v1/lab-tests/{}",
            find_test(&client, "Complete Blood Count").await.id
        ))
        .await
        .unwrap();
    assert!(cbc.test.is_panel);
    assert_eq!(cbc.components.len(), 8);

    // A clinic can define its own test with its own values and no
    // LOINC at all; it gets a stable local code.
    let widal_custom: LabTestDetail = client
        .post_json(
            "/api/v1/lab-tests",
            &LabTestInput {
                display_name: "Widal (Custom Slide)".into(),
                category: Some("Serology & Immunology".into()),
                specimen_type: Some("Serum".into()),
                tube_type: Some("Plain - Red Top".into()),
                value_type: Some("CODED".into()),
                allowed_values: vec!["Negative".into(), "Positive".into()],
                normal_values: vec!["Negative".into()],
                price_ugx: 5000,
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    assert!(widal_custom.test.local_code.starts_with("LAB-"));
    assert_eq!(widal_custom.test.loinc_code, None);

    let (patient, encounter) = make_encounter(&client).await;
    let hb = find_test(&client, "Haemoglobin").await;
    let preg = find_test(&client, "Pregnancy Test (Urine)").await;

    // Doctor orders (idempotent retry is safe).
    let order_input = CreateLabOrderInput {
        patient_id: patient.id,
        encounter_id: Some(encounter.id),
        test_ids: vec![hb.id, malaria.id, preg.id, widal_custom.test.id],
        priority: Some("STAT".into()),
        reason: Some("Fever, ?malaria + anaemia".into()),
    };
    let order: LabOrder = client
        .post_json("/api/v1/lab-orders", &order_input, Some("lab-order-1"))
        .await
        .unwrap();
    assert!(
        order.order_number.starts_with("LAB-"),
        "{}",
        order.order_number
    );
    assert_eq!(order.status, "ORDERED");
    let replay: LabOrder = client
        .post_json("/api/v1/lab-orders", &order_input, Some("lab-order-1"))
        .await
        .unwrap();
    assert_eq!(order.id, replay.id);

    // Specimens accessioned (blood + urine).
    let blood: LabSample = client
        .post_json(
            &format!("/api/v1/lab-orders/{}/samples", order.id),
            &SampleInput {
                specimen_type: Some("Blood".into()),
                tube_type: Some("EDTA - Purple Top".into()),
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    assert!(blood.accession_number.starts_with("SPC-"));
    let urine: LabSample = client
        .post_json(
            &format!("/api/v1/lab-orders/{}/samples", order.id),
            &SampleInput {
                specimen_type: Some("Urine".into()),
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();

    // Results entered; preliminary rows can be corrected pre-verify.
    let first: LabResult = client
        .post_json(
            &format!("/api/v1/lab-orders/{}/results", order.id),
            &ResultInput {
                component_test_id: hb.id,
                sample_id: Some(blood.id),
                value_numeric: Some(9.9),
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    assert_eq!(first.flag, "L");
    let hb_result: LabResult = client
        .post_json(
            &format!("/api/v1/lab-orders/{}/results", order.id),
            &ResultInput {
                component_test_id: hb.id,
                sample_id: Some(blood.id),
                value_numeric: Some(9.8),
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        hb_result.id, first.id,
        "re-entry updates the preliminary row"
    );
    assert_eq!(hb_result.value_numeric, Some(9.8));

    let bad: Result<LabResult, _> = client
        .post_json(
            &format!("/api/v1/lab-orders/{}/results", order.id),
            &ResultInput {
                component_test_id: malaria.id,
                value_code: Some("Whatever".into()),
                ..Default::default()
            },
            None,
        )
        .await;
    assert!(bad.is_err(), "non-allowed coded value must be rejected");

    for (test_id, code, sample) in [
        (malaria.id, "Positive 2+", Some(blood.id)),
        (preg.id, "Negative", Some(urine.id)),
        (widal_custom.test.id, "Positive", Some(blood.id)),
    ] {
        let entered: LabResult = client
            .post_json(
                &format!("/api/v1/lab-orders/{}/results", order.id),
                &ResultInput {
                    component_test_id: test_id,
                    sample_id: sample,
                    value_code: Some(code.into()),
                    ..Default::default()
                },
                None,
            )
            .await
            .unwrap();
        assert_eq!(entered.status, "PRELIMINARY");
    }

    // Verify completes the order exactly once.
    let view: LabOrderView = client
        .post_json(
            &format!("/api/v1/lab-orders/{}/verify", order.id),
            &VerifyLabOrderInput::default(),
            Some("verify-1"),
        )
        .await
        .unwrap();
    assert_eq!(view.order.status, ORDER_COMPLETED);
    assert!(view.results.iter().all(|r| r.status == RESULT_VERIFIED));
    let twice: Result<LabOrderView, _> = client
        .post_json(
            &format!("/api/v1/lab-orders/{}/verify", order.id),
            &VerifyLabOrderInput::default(),
            None,
        )
        .await;
    assert!(twice.is_err(), "completed order cannot verify again");

    // Patient flowsheet + trend read verified rows only.
    let results: Vec<LabResult> = client
        .get_json(&format!("/api/v1/patients/{}/lab-results", patient.id))
        .await
        .unwrap();
    assert_eq!(results.len(), 4);
    let hb_row = results
        .iter()
        .find(|r| r.component_test_id == hb.id)
        .unwrap();
    assert_eq!(hb_row.flag, "L");
    assert_eq!(hb_row.flag_label, "Lower than normal");
    let trend: Vec<LabResult> = client
        .get_json_query(
            &format!("/api/v1/patients/{}/lab-results/trend", patient.id),
            &[("test_id", &hb.id.to_string())],
        )
        .await
        .unwrap();
    assert_eq!(trend.len(), 1);

    // The custom priced test lands on the encounter invoice; the
    // seeded zero-priced tests add zero-priced lines.
    let invoice: InvoiceDetail = client
        .post_json(
            &format!("/api/v1/encounters/{}/invoice", encounter.id),
            &(),
            None,
        )
        .await
        .unwrap();
    let lab_lines: Vec<_> = invoice
        .items
        .iter()
        .filter(|i| i.item_type == "LABORATORY")
        .collect();
    assert_eq!(lab_lines.len(), 4);
    assert!(lab_lines.iter().any(|i| i.total == 5000));
    assert_eq!(invoice.invoice.total, 5000);

    // Amendment: new verified row, original superseded, chart
    // still shows exactly one Hb value (the amended one).
    let amended: LabResult = client
        .post_json(
            &format!("/api/v1/lab-results/{}/amend", hb_row.id),
            &AmendResultInput {
                reason: "Repeat sample reviewed".into(),
                value_numeric: Some(11.0),
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    assert_ne!(amended.id, hb_row.id);
    assert_eq!(amended.status, RESULT_VERIFIED);
    let after: Vec<LabResult> = client
        .get_json(&format!("/api/v1/patients/{}/lab-results", patient.id))
        .await
        .unwrap();
    assert_eq!(after.len(), 4);
    let hb_after = after.iter().find(|r| r.component_test_id == hb.id).unwrap();
    assert_eq!(hb_after.id, amended.id);
    assert_eq!(hb_after.value_numeric, Some(11.0));

    // Editing a verified result directly is refused.
    let edit: Result<LabResult, _> = client
        .post_json(
            &format!("/api/v1/lab-orders/{}/results", order.id),
            &ResultInput {
                component_test_id: hb.id,
                value_numeric: Some(12.0),
                ..Default::default()
            },
            None,
        )
        .await;
    assert!(edit.is_err());

    let dashboard: DashboardSummary = client.get_json("/api/v1/dashboard").await.unwrap();
    assert_eq!(dashboard.pending_lab_orders, 0);

    server.abort();
}

#[tokio::test]
async fn critical_result_requires_notification() {
    let (state, base, server) = start().await;
    let client = pair(&base, &state, "Lab PC").await;
    let (patient, encounter) = make_encounter(&client).await;
    let potassium = find_test(&client, "Potassium (K+)").await;

    let order: LabOrder = client
        .post_json(
            "/api/v1/lab-orders",
            &CreateLabOrderInput {
                patient_id: patient.id,
                encounter_id: Some(encounter.id),
                test_ids: vec![potassium.id],
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    let _sample: LabSample = client
        .post_json(
            &format!("/api/v1/lab-orders/{}/samples", order.id),
            &SampleInput::default(),
            None,
        )
        .await
        .unwrap();
    let entered: LabResult = client
        .post_json(
            &format!("/api/v1/lab-orders/{}/results", order.id),
            &ResultInput {
                component_test_id: potassium.id,
                value_numeric: Some(6.8),
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    assert_eq!(entered.flag, "HH");

    let blocked: Result<LabOrderView, _> = client
        .post_json(
            &format!("/api/v1/lab-orders/{}/verify", order.id),
            &VerifyLabOrderInput::default(),
            None,
        )
        .await;
    assert!(
        blocked.is_err(),
        "critical verify without notification must fail"
    );

    let view: LabOrderView = client
        .post_json(
            &format!("/api/v1/lab-orders/{}/verify", order.id),
            &VerifyLabOrderInput {
                critical_notified_to: Some("Dr Okello".into()),
                ..Default::default()
            },
            None,
        )
        .await
        .unwrap();
    assert_eq!(view.order.status, ORDER_COMPLETED);
    assert_eq!(
        view.order.critical_notified_to.as_deref(),
        Some("Dr Okello")
    );

    server.abort();
}
