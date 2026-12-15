//! Backup/restore drill: a consistent `VACUUM INTO` snapshot taken
//! after patient 1 exists must restore exactly that state — later
//! writes (patient 2) are rolled back, counters continue from the
//! snapshot, and the audit trail up to the snapshot survives.
//!
//! This backs the Settings-screen restore procedure: close the app,
//! replace `droryx.db` with the backup file, reopen.

use app_core::domain::patients::PatientInput;
use app_core::services::ClinicServices;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

fn temp_dir(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("droryx-restore-{tag}-{}", Uuid::new_v4()))
}

fn patient_input(name: &str) -> PatientInput {
    PatientInput {
        first_name: name.to_string(),
        last_name: "Doe".to_string(),
        sex: "F".to_string(),
        ..Default::default()
    }
}

#[test]
fn restore_returns_to_snapshot_state() {
    let dir = temp_dir("drill");
    std::fs::create_dir_all(&dir).unwrap();
    let db_path = dir.join("droryx.db");
    let backup_path = dir.join("backups").join("droryx-backup-test.db");
    std::fs::create_dir_all(backup_path.parent().unwrap()).unwrap();

    // Live database with one patient, then snapshot it.
    let first_number;
    {
        let conn = app_core::db::open(&db_path).unwrap();
        app_core::db::init_schema(&conn).unwrap();
        let db = Arc::new(Mutex::new(conn));
        let services = ClinicServices::new(db.clone());
        let first = services
            .patients
            .create(patient_input("Jane"), "test-device", None)
            .unwrap();
        first_number = first.patient_number.clone();

        {
            let conn = db.lock().unwrap();
            let sql = format!(
                "VACUUM INTO '{}'",
                backup_path.display().to_string().replace('\'', "''")
            );
            conn.execute_batch(&sql).unwrap();
        } // guard dropped before the next service call locks again

        // A write after the snapshot: must NOT survive the restore.
        let second = services
            .patients
            .create(patient_input("John"), "test-device", None)
            .unwrap();
        assert_ne!(second.patient_number, first_number);
        // services + conn drop here (WAL checkpointed on close).
    }

    // Restore: app closed, swap the live file for the snapshot.
    std::fs::copy(&backup_path, &db_path).unwrap();
    for suffix in ["-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", db_path.display()));
    }

    // Reopen: Jane present with her number, John gone, audit intact,
    // and numbering continues from the snapshot counter.
    let conn = app_core::db::open(&db_path).unwrap();
    app_core::db::init_schema(&conn).unwrap();
    let db = Arc::new(Mutex::new(conn));
    let services = ClinicServices::new(db.clone());
    let patients = services.patients.list(None).unwrap();
    assert_eq!(patients.len(), 1, "only the snapshotted patient survives");
    assert_eq!(patients[0].patient_number, first_number);

    let audit_count: i64 = {
        let conn = db.lock().unwrap();
        conn.query_row(
            "SELECT COUNT(*) FROM audit_logs WHERE action = 'PATIENT_CREATED'",
            [],
            |row| row.get(0),
        )
        .unwrap()
    };
    assert_eq!(audit_count, 1, "audit trail restored to snapshot point");

    let third = services
        .patients
        .create(patient_input("Mary"), "test-device", None)
        .unwrap();
    assert!(
        third.patient_number.starts_with("PT-000002-"),
        "counter continues from snapshot, got {}",
        third.patient_number
    );

    let _ = std::fs::remove_dir_all(&dir);
}
