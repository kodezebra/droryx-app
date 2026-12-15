//! Data safety actions for the Settings screen: patients JSON
//! export/import (works in every role, through the existing adapter)
//! and a consistent database snapshot for computers that own the
//! data (host/standalone).
//!
//! Deliberately file-based, no file dialog dependency: exports and
//! backups land in `<data-dir>/exports` and `<data-dir>/backups`, and
//! import reads `<data-dir>/exports/patients-import.json`. The
//! Settings screen shows the exact paths, so nothing is hidden in a
//! dialog the user can't find again.

use crate::adapter::ClinicAdapter;
use app_core::domain::patients::{Patient, PatientInput};
use std::path::{Path, PathBuf};
use tokio::runtime::Runtime;
use uuid::Uuid;

fn stamp() -> String {
    chrono::Local::now().format("%Y%m%d-%H%M%S").to_string()
}

/// Write patients as a pretty JSON array. Import reads the input
/// fields and ignores ids/numbers/timestamps (fresh numbers are
/// issued by the host, so an imported patient is a new patient).
pub fn write_patients_export(patients: &[Patient], path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(patients).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}

/// Read an export file back as patient inputs (extra fields ignored).
pub fn read_patients_import(path: &Path) -> Result<Vec<PatientInput>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

/// Export every patient (through whichever transport is live) to a
/// timestamped JSON file under `<data-dir>/exports`.
pub fn export_patients(
    adapter: &ClinicAdapter,
    rt: &Runtime,
    data_dir: &Path,
) -> Result<PathBuf, String> {
    let patients = adapter.list_patients(rt, None)?;
    let path = data_dir
        .join("exports")
        .join(format!("patients-export-{}.json", stamp()));
    write_patients_export(&patients, &path)?;
    Ok(path)
}

/// Import patients from `<data-dir>/exports/patients-import.json`,
/// creating each as a new patient (fresh number). Returns
/// `(imported, failed)`.
pub fn import_patients(
    adapter: &ClinicAdapter,
    rt: &Runtime,
    data_dir: &Path,
) -> Result<(usize, usize), String> {
    let path = data_dir.join("exports").join("patients-import.json");
    let inputs = read_patients_import(&path)?;
    let (mut ok, mut failed) = (0usize, 0usize);
    for input in inputs {
        let key = Uuid::new_v4().to_string();
        match adapter.create_patient(rt, input, Some(&key)) {
            Ok(_) => ok += 1,
            Err(_) => failed += 1,
        }
    }
    Ok((ok, failed))
}

/// A consistent snapshot of the product database via SQLite `VACUUM INTO`
/// (safe while the host server has the database open in WAL mode: the
/// snapshot is taken in a read transaction on its own connection).
pub fn backup_database_file(db_path: &Path, data_dir: &Path) -> Result<PathBuf, String> {
    let dir = data_dir.join("backups");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("droryx-backup-{}.db", stamp()));
    let conn = rusqlite::Connection::open(db_path).map_err(|e| e.to_string())?;
    // VACUUM INTO takes a string literal, not a bound parameter.
    let sql = format!(
        "VACUUM INTO '{}'",
        path.display().to_string().replace('\'', "''")
    );
    conn.execute_batch(&sql).map_err(|e| e.to_string())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_core::domain::patients::PatientInput;

    fn temp_dir(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("droryx-backup-{tag}-{}", Uuid::new_v4()))
    }

    fn sample_patient() -> Patient {
        Patient {
            id: Uuid::new_v4(),
            patient_number: "PT-000001-1".into(),
            first_name: "Jane".into(),
            middle_name: None,
            last_name: "Doe".into(),
            sex: "F".into(),
            date_of_birth: None,
            phone: Some("0700000000".into()),
            address: None,
            next_of_kin: None,
            next_of_kin_phone: None,
            allergies: None,
            blood_group: Some("O+".into()),
            chronic_conditions: None,
            billing_account_id: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    #[test]
    fn export_import_roundtrip_preserves_names() {
        let dir = temp_dir("roundtrip");
        let path = dir.join("exports").join("patients.json");
        write_patients_export(&[sample_patient()], &path).unwrap();
        let inputs: Vec<PatientInput> = read_patients_import(&path).unwrap();
        assert_eq!(inputs.len(), 1);
        assert_eq!(inputs[0].first_name, "Jane");
        assert_eq!(inputs[0].blood_group.as_deref(), Some("O+"));
    }

    #[test]
    fn database_backup_is_a_consistent_copy() {
        let dir = temp_dir("db");
        std::fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("droryx.db");
        {
            let conn = rusqlite::Connection::open(&db_path).unwrap();
            conn.execute_batch(
                "CREATE TABLE patients (id INTEGER PRIMARY KEY, first_name TEXT); INSERT INTO patients (first_name) VALUES ('Jane');",
            )
            .unwrap();
        }
        let backup = backup_database_file(&db_path, &dir).unwrap();
        assert!(backup.exists());
        let conn = rusqlite::Connection::open(&backup).unwrap();
        let name: String = conn
            .query_row("SELECT first_name FROM patients", [], |row| row.get(0))
            .unwrap();
        assert_eq!(name, "Jane");
    }
}
