//! Clinical documentation on an open encounter: vitals, SOAP notes,
//! diagnoses, encounter detail/close, and the daily dashboard counts.
//! Status rules are enforced here on the host.

use crate::db::{lab_repo, patients_repo, prescriptions_repo, queue_repo, support, visits_repo};
use crate::domain::clinical::*;
use crate::error::{AppError, Result};
use chrono::Utc;
use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Clone)]
pub struct ClinicalService {
    db: Arc<Mutex<Connection>>,
}

impl ClinicalService {
    pub fn new(db: Arc<Mutex<Connection>>) -> Self {
        Self { db }
    }

    fn require_open_encounter(conn: &Connection, encounter_id: Uuid) -> Result<Encounter> {
        let encounter = visits_repo::require_encounter(conn, encounter_id)?;
        if encounter.status != ENCOUNTER_IN_PROGRESS {
            return Err(AppError::validation("encounter is closed"));
        }
        Ok(encounter)
    }

    pub fn get_encounter(&self, id: Uuid) -> Result<Encounter> {
        let db = self.db.lock().expect("db lock poisoned");
        visits_repo::require_encounter(&db, id)
    }

    pub fn list_encounters(&self, patient_id: Uuid) -> Result<Vec<Encounter>> {
        let db = self.db.lock().expect("db lock poisoned");
        visits_repo::list_encounters_for_patient(&db, patient_id)
    }

    pub fn detail(&self, encounter_id: Uuid) -> Result<EncounterDetail> {
        let db = self.db.lock().expect("db lock poisoned");
        let encounter = visits_repo::require_encounter(&db, encounter_id)?;
        let patient = patients_repo::require(&db, encounter.patient_id)?;
        Ok(EncounterDetail {
            vitals: visits_repo::list_vitals(&db, encounter_id)?,
            notes: visits_repo::list_notes(&db, encounter_id)?,
            diagnoses: visits_repo::list_diagnoses(&db, encounter_id)?,
            prescriptions: prescriptions_repo::list_for_encounter(&db, encounter_id)?,
            lab_orders: lab_repo::list_orders_for_encounter(&db, encounter_id)?,
            encounter,
            patient,
        })
    }

    pub fn add_vitals(
        &self,
        encounter_id: Uuid,
        input: VitalsInput,
        actor: &str,
    ) -> Result<Vitals> {
        input.validate()?;
        if input.is_empty() {
            return Err(AppError::validation("record at least one vital sign"));
        }
        let db = self.db.lock().expect("db lock poisoned");
        Self::require_open_encounter(&db, encounter_id)?;
        let vitals = Vitals {
            id: Uuid::new_v4(),
            encounter_id,
            recorded_by: Some(actor.to_string()),
            temperature: input.temperature,
            blood_pressure_systolic: input.blood_pressure_systolic,
            blood_pressure_diastolic: input.blood_pressure_diastolic,
            pulse: input.pulse,
            respiratory_rate: input.respiratory_rate,
            spo2: input.spo2,
            weight: input.weight,
            height: input.height,
            blood_glucose: input.blood_glucose,
            pain_score: input.pain_score,
            recorded_at: Utc::now(),
        };
        visits_repo::insert_vitals(&db, &vitals)?;
        support::audit(
            &db,
            actor,
            "VITALS_RECORDED",
            "encounter",
            &encounter_id.to_string(),
            None,
        )?;
        Ok(vitals)
    }

    pub fn create_note(
        &self,
        encounter_id: Uuid,
        input: ClinicalNoteInput,
        actor: &str,
    ) -> Result<ClinicalNote> {
        input.validate()?;
        let db = self.db.lock().expect("db lock poisoned");
        Self::require_open_encounter(&db, encounter_id)?;
        let now = Utc::now();
        let note = ClinicalNote {
            id: Uuid::new_v4(),
            encounter_id,
            author_id: Some(actor.to_string()),
            subjective: input.subjective,
            objective: input.objective,
            assessment: input.assessment,
            plan: input.plan,
            status: NOTE_DRAFT.to_string(),
            created_at: now,
            updated_at: now,
            signed_at: None,
        };
        visits_repo::insert_note(&db, &note)?;
        support::audit(
            &db,
            actor,
            "NOTE_CREATED",
            "clinical_note",
            &note.id.to_string(),
            Some(encounter_id.to_string()),
        )?;
        Ok(note)
    }

    pub fn update_note(
        &self,
        note_id: Uuid,
        input: ClinicalNoteInput,
        actor: &str,
    ) -> Result<ClinicalNote> {
        input.validate()?;
        let db = self.db.lock().expect("db lock poisoned");
        let mut note = visits_repo::require_note(&db, note_id)?;
        if note.status != NOTE_DRAFT {
            return Err(AppError::validation(
                "signed notes cannot be edited; add an amendment note instead",
            ));
        }
        Self::require_open_encounter(&db, note.encounter_id)?;
        note.subjective = input.subjective;
        note.objective = input.objective;
        note.assessment = input.assessment;
        note.plan = input.plan;
        note.updated_at = Utc::now();
        visits_repo::update_note(&db, &note)?;
        support::audit(
            &db,
            actor,
            "NOTE_UPDATED",
            "clinical_note",
            &note.id.to_string(),
            None,
        )?;
        visits_repo::require_note(&db, note_id)
    }

    pub fn sign_note(&self, note_id: Uuid, actor: &str) -> Result<ClinicalNote> {
        let db = self.db.lock().expect("db lock poisoned");
        let note = visits_repo::require_note(&db, note_id)?;
        if note.status != NOTE_DRAFT {
            return Err(AppError::validation("note is already signed"));
        }
        visits_repo::sign_note(&db, note_id, &Utc::now().to_rfc3339())?;
        support::audit(
            &db,
            actor,
            "NOTE_SIGNED",
            "clinical_note",
            &note.id.to_string(),
            Some(note.encounter_id.to_string()),
        )?;
        visits_repo::require_note(&db, note_id)
    }

    pub fn add_diagnosis(
        &self,
        encounter_id: Uuid,
        input: DiagnosisInput,
        actor: &str,
    ) -> Result<Diagnosis> {
        let code = input.icd10_code.trim().to_uppercase();
        if code.is_empty() || code.chars().count() > 20 {
            return Err(AppError::validation(
                "ICD-10 code is required (max 20 chars)",
            ));
        }
        let description = input.description.trim().to_string();
        if description.is_empty() {
            return Err(AppError::validation("diagnosis description is required"));
        }
        let dtype = input
            .diagnosis_type
            .as_deref()
            .unwrap_or("PRIMARY")
            .trim()
            .to_uppercase();
        if !DIAGNOSIS_TYPES.contains(&dtype.as_str()) {
            return Err(AppError::validation(
                "diagnosis type must be PRIMARY or SECONDARY",
            ));
        }
        let db = self.db.lock().expect("db lock poisoned");
        Self::require_open_encounter(&db, encounter_id)?;
        let diagnosis = Diagnosis {
            id: Uuid::new_v4(),
            encounter_id,
            icd10_code: code,
            description,
            diagnosis_type: dtype,
            created_by: Some(actor.to_string()),
            created_at: Utc::now(),
        };
        visits_repo::insert_diagnosis(&db, &diagnosis)?;
        support::audit(
            &db,
            actor,
            "DIAGNOSIS_ADDED",
            "diagnosis",
            &diagnosis.id.to_string(),
            Some(diagnosis.icd10_code.clone()),
        )?;
        Ok(diagnosis)
    }

    /// Closing completes the queue entry (and linked appointment).
    pub fn close_encounter(&self, encounter_id: Uuid, actor: &str) -> Result<Encounter> {
        let db = self.db.lock().expect("db lock poisoned");
        Self::require_open_encounter(&db, encounter_id)?;
        if !visits_repo::has_signed_note(&db, encounter_id)? {
            return Err(AppError::validation(
                "sign a clinical note before closing the encounter",
            ));
        }
        let now = Utc::now().to_rfc3339();
        visits_repo::close_encounter(&db, encounter_id, actor, &now)?;
        if let Some(entry) = queue_repo::find_queue_by_encounter(&db, encounter_id)? {
            queue_repo::set_queue_status(
                &db,
                entry.id,
                QUEUE_COMPLETED,
                None,
                Some(now.clone()),
                None,
            )?;
        }
        support::audit(
            &db,
            actor,
            "ENCOUNTER_CLOSED",
            "encounter",
            &encounter_id.to_string(),
            None,
        )?;
        visits_repo::require_encounter(&db, encounter_id)
    }

    // -- Dashboard -----------------------------------------------------

    pub fn dashboard(&self) -> Result<DashboardSummary> {
        let db = self.db.lock().expect("db lock poisoned");
        let today = support::today_local();
        let in_30d = (chrono::Local::now() + chrono::Duration::days(30))
            .format("%Y-%m-%d")
            .to_string();
        let count = |sql: &str, params: &[String]| -> Result<i64> {
            let params: Vec<&dyn rusqlite::ToSql> =
                params.iter().map(|p| p as &dyn rusqlite::ToSql).collect();
            Ok(db.query_row(sql, rusqlite::params_from_iter(params), |r| r.get(0))?)
        };
        let t = vec![today.clone()];
        Ok(DashboardSummary {
            waiting_today: count(
                "SELECT COUNT(*) FROM queue_entries WHERE queue_date = ?1 AND status = 'WAITING'",
                &t,
            )?,
            // started_at is stored UTC; compare on the clinic-local
            // calendar day (localtime), not the UTC date part.
            in_progress_today: count(
                "SELECT COUNT(*) FROM encounters WHERE status = 'IN_PROGRESS' \
                 AND substr(datetime(started_at, 'localtime'), 1, 10) = ?1",
                &t,
            )?,
            encounters_today: count(
                "SELECT COUNT(*) FROM encounters \
                 WHERE substr(datetime(started_at, 'localtime'), 1, 10) = ?1",
                &t,
            )?,
            pending_prescriptions: count(
                "SELECT COUNT(*) FROM prescriptions \
                 WHERE status IN ('PENDING', 'PARTIALLY_DISPENSED')",
                &[],
            )?,
            pending_lab_orders: count(
                "SELECT COUNT(*) FROM lab_orders \
                 WHERE status IN ('ORDERED', 'IN_PROGRESS')",
                &[],
            )?,
            unpaid_invoices: count("SELECT COUNT(*) FROM invoices WHERE status != 'PAID'", &[])?,
            outstanding_ugx: count(
                "SELECT coalesce(SUM(i.total - (SELECT coalesce(SUM(p.amount), 0) \
                 FROM payments p WHERE p.invoice_id = i.id)), 0) \
                 FROM invoices i WHERE i.status != 'PAID'",
                &[],
            )?,
            expiring_batches_30d: count(
                "SELECT COUNT(*) FROM stock_batches WHERE quantity_remaining > 0 \
                 AND expiry_date <= ?1",
                &[in_30d],
            )?,
            low_stock_medicines: count(
                "SELECT COUNT(*) FROM medicines m WHERE m.is_active = 1 AND \
                 coalesce((SELECT SUM(quantity_remaining) FROM stock_batches b \
                           WHERE b.medicine_id = m.id), 0) <= 5",
                &[],
            )?,
        })
    }
}
