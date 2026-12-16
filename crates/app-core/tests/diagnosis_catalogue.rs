//! Diagnosis catalogue: seeded count/search, seed correction and
//! custom-entry survival across re-seeds, and in-place upgrade of a
//! legacy (pre-catalogue) `diagnoses` table.

use app_core::db::{init_schema, open, visits_repo};
use app_core::domain::clinical::Diagnosis;
use app_core::domain::diagnosis_catalog::DiagnosisCatalogueInput;
use app_core::services::ClinicServices;
use chrono::Utc;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

fn temp_db(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("droryx-diag-{tag}-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("droryx.db")
}

fn services_on(path: &Path) -> (Arc<Mutex<rusqlite::Connection>>, ClinicServices) {
    let conn = open(path).unwrap();
    init_schema(&conn).unwrap();
    let db = Arc::new(Mutex::new(conn));
    (db.clone(), ClinicServices::new(db))
}

#[test]
fn seeded_catalogue_searches_and_survives_reseed() {
    let path = temp_db("seed");
    let (db, services) = services_on(&path);

    let seeded: i64 = db
        .lock()
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM diagnosis_catalogue WHERE is_seeded = 1 AND is_active = 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(seeded >= 700, "expected ~700 seeded rows, got {seeded}");

    let bp = services
        .clinical
        .search_diagnosis_catalogue("high bp", None, 5)
        .unwrap();
    assert_eq!(
        bp.first().and_then(|e| e.icd10_code.as_deref()),
        Some("I10")
    );

    let foot = services
        .clinical
        .search_diagnosis_catalogue("athlete foot", None, 5)
        .unwrap();
    assert_eq!(
        foot.first().and_then(|e| e.icd10_code.as_deref()),
        Some("B35.3"),
        "athlete foot must find tinea pedis first: {foot:?}"
    );

    // Clinic-added entry (code optional) + dedupe on re-create.
    let input = DiagnosisCatalogueInput {
        description: "Clinic-only uncoded impression ZZZ".into(),
        category: "Skin".into(),
        ..Default::default()
    };
    let first = services
        .clinical
        .create_diagnosis_catalogue(input.clone(), "test")
        .unwrap();
    assert!(!first.is_seeded && first.icd10_code.is_none());
    let again = services
        .clinical
        .create_diagnosis_catalogue(input, "test")
        .unwrap();
    assert_eq!(again.id, first.id);

    // Corrupt a seeded title, then re-init: the seed sync restores
    // it, and the custom entry survives untouched.
    {
        let conn = db.lock().unwrap();
        conn.execute(
            "UPDATE diagnosis_catalogue SET description = 'WRONG' \
             WHERE upper(icd10_code) = 'I10'",
            [],
        )
        .unwrap();
        init_schema(&conn).unwrap();
    }
    let bp = services
        .clinical
        .search_diagnosis_catalogue("I10", None, 5)
        .unwrap();
    assert!(
        bp.first().unwrap().description.contains("hypertension"),
        "seed sync must restore the I10 title: {:?}",
        bp.first()
    );
    let custom: i64 = db
        .lock()
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM diagnosis_catalogue WHERE is_seeded = 0",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(custom, 1);
}

#[test]
fn legacy_diagnoses_table_upgrades_in_place() {
    let path = temp_db("legacy");
    let encounter_id = Uuid::new_v4();
    let conn = open(&path).unwrap();
    // Pre-catalogue shape (migration 0004): NOT NULL code, no link.
    conn.execute_batch(
        "CREATE TABLE diagnoses (
             id TEXT PRIMARY KEY,
             encounter_id TEXT NOT NULL,
             icd10_code TEXT NOT NULL,
             description TEXT NOT NULL,
             diagnosis_type TEXT NOT NULL DEFAULT 'PRIMARY',
             created_by TEXT,
             created_at TEXT NOT NULL
         );",
    )
    .unwrap();
    conn.execute(
        "INSERT INTO diagnoses (id, encounter_id, icd10_code, description, \
         diagnosis_type, created_by, created_at) VALUES (?1, ?2, 'J06.9', \
         'Acute upper respiratory infection', 'PRIMARY', 'legacy', '2026-01-01T00:00:00Z')",
        rusqlite::params![Uuid::new_v4().to_string(), encounter_id.to_string()],
    )
    .unwrap();

    init_schema(&conn).unwrap();
    // Re-running startup migrations stays a no-op for this table.
    init_schema(&conn).unwrap();

    let listed = visits_repo::list_diagnoses(&conn, encounter_id).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].icd10_code.as_deref(), Some("J06.9"));
    assert_eq!(listed[0].catalogue_id, None);

    // A code-less diagnosis now saves and reads back as None.
    let uncoded = Diagnosis {
        id: Uuid::new_v4(),
        encounter_id,
        icd10_code: None,
        description: "Free-text impression without a code".into(),
        diagnosis_type: "SECONDARY".into(),
        catalogue_id: None,
        created_by: Some("test".into()),
        created_at: Utc::now(),
    };
    visits_repo::insert_diagnosis(&conn, &uncoded).unwrap();
    let listed = visits_repo::list_diagnoses(&conn, encounter_id).unwrap();
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[1].icd10_code, None);
    assert_eq!(listed[1].description, "Free-text impression without a code");
}
