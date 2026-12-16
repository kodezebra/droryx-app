//! One clinic API for the UI, two transports: in-process services on
//! the host/standalone, HTTP via `lan-net` on a client. Screens never
//! care which. Local calls audit as the signed-in user (`actor`),
//! defaulting to `"host"` before login; remote calls carry the
//! session token and the host derives the user server-side.

use app_core::domain::clinical::{
    Appointment, AppointmentInput, ClinicalNote, ClinicalNoteInput, DashboardSummary, Diagnosis,
    DiagnosisInput, Encounter, EncounterDetail, QueueEntry, QueueEntryView, Vitals, VitalsInput,
};
use app_core::domain::patients::{Patient, PatientInput};
use app_core::domain::users::CurrentUser;
use app_core::services::ClinicServices;
use lan_net::LanClient;
use std::ops::Deref;
use tokio::runtime::Runtime;
use uuid::Uuid;

/// Local (in-process) adapter state: services plus the audit actor
/// for service calls made on this machine.
#[derive(Clone)]
pub struct LocalServices {
    pub services: ClinicServices,
    pub actor: String,
}

impl LocalServices {
    pub fn new(services: ClinicServices) -> Self {
        Self {
            services,
            actor: "host".to_string(),
        }
    }
}

impl Deref for LocalServices {
    type Target = ClinicServices;

    fn deref(&self) -> &Self::Target {
        &self.services
    }
}

#[derive(Clone)]
pub enum ClinicAdapter {
    Local(LocalServices),
    Remote(LanClient),
}

impl ClinicAdapter {
    /// Signed-in identity applied to subsequent calls: local audit
    /// actor becomes the user id; remote client carries the session.
    pub fn signed_in(&self, user: &CurrentUser, token: Option<String>) -> Self {
        match self {
            Self::Local(local) => Self::Local(LocalServices {
                services: local.services.clone(),
                actor: user.user_id.to_string(),
            }),
            Self::Remote(client) => Self::Remote(client.clone().with_session_token(token)),
        }
    }

    /// Clears any signed-in identity (lock/logout).
    pub fn signed_out(&self) -> Self {
        match self {
            Self::Local(local) => Self::Local(LocalServices::new(local.services.clone())),
            Self::Remote(client) => Self::Remote(client.clone().with_session_token(None)),
        }
    }
}

impl ClinicAdapter {
    pub fn list_patients(
        &self,
        rt: &Runtime,
        search: Option<&str>,
    ) -> Result<Vec<Patient>, String> {
        match self {
            Self::Local(s) => s.patients.list(search).map_err(|e| e.to_string()),
            Self::Remote(c) => {
                let query: Vec<(&str, &str)> = match search.filter(|q| !q.trim().is_empty()) {
                    Some(q) => vec![("q", q)],
                    None => vec![],
                };
                rt.block_on(c.get_json_query("/api/v1/patients", &query))
                    .map_err(|e| e.to_string())
            }
        }
    }

    pub fn create_patient(
        &self,
        rt: &Runtime,
        input: PatientInput,
        key: Option<&str>,
    ) -> Result<Patient, String> {
        match self {
            Self::Local(s) => s
                .patients
                .create(input, &s.actor, key)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json("/api/v1/patients", &input, key))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn create_appointment(
        &self,
        rt: &Runtime,
        input: AppointmentInput,
    ) -> Result<Appointment, String> {
        match self {
            Self::Local(s) => s
                .visits
                .create_appointment(input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json("/api/v1/appointments", &input, None))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn list_appointments(&self, rt: &Runtime) -> Result<Vec<Appointment>, String> {
        match self {
            Self::Local(s) => s
                .visits
                .list_appointments(None, None)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json("/api/v1/appointments"))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn cancel_appointment(&self, rt: &Runtime, id: Uuid) -> Result<Appointment, String> {
        match self {
            Self::Local(s) => s
                .visits
                .cancel_appointment(id, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(&format!("/api/v1/appointments/{id}/cancel"), &(), None))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn check_in_appointment(&self, rt: &Runtime, id: Uuid) -> Result<QueueEntry, String> {
        match self {
            Self::Local(s) => s
                .visits
                .check_in_appointment(id, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(&format!("/api/v1/appointments/{id}/check-in"), &(), None))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn list_queue(&self, rt: &Runtime) -> Result<Vec<QueueEntryView>, String> {
        match self {
            Self::Local(s) => s.visits.list_queue(None).map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json("/api/v1/queue"))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn create_queue(&self, rt: &Runtime, patient_id: Uuid) -> Result<QueueEntry, String> {
        let input = app_core::domain::clinical::QueueInput {
            patient_id,
            ..Default::default()
        };
        match self {
            Self::Local(s) => s
                .visits
                .create_queue_entry(input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json("/api/v1/queue", &input, None))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn call_queue(&self, rt: &Runtime, id: Uuid) -> Result<QueueEntry, String> {
        match self {
            Self::Local(s) => s.visits.call_queue(id, &s.actor).map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(&format!("/api/v1/queue/{id}/call"), &(), None))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn start_queue(&self, rt: &Runtime, id: Uuid) -> Result<Encounter, String> {
        match self {
            Self::Local(s) => s
                .visits
                .start_queue(id, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(&format!("/api/v1/queue/{id}/start"), &(), None))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn end_queue(&self, rt: &Runtime, id: Uuid, status: &str) -> Result<QueueEntry, String> {
        let path = format!(
            "/api/v1/queue/{id}/{}",
            if status == "CANCELLED" {
                "cancel"
            } else {
                "no-show"
            }
        );
        match self {
            Self::Local(s) => s
                .visits
                .end_queue(id, status, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(&path, &(), None))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn dashboard(&self, rt: &Runtime) -> Result<DashboardSummary, String> {
        match self {
            Self::Local(s) => s.clinical.dashboard().map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json("/api/v1/dashboard"))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn encounter_detail(&self, rt: &Runtime, id: Uuid) -> Result<EncounterDetail, String> {
        match self {
            Self::Local(s) => s.clinical.detail(id).map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json(&format!("/api/v1/encounters/{id}/detail")))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn list_patient_encounters(
        &self,
        rt: &Runtime,
        patient_id: Uuid,
    ) -> Result<Vec<Encounter>, String> {
        match self {
            Self::Local(s) => s
                .clinical
                .list_encounters(patient_id)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json(&format!("/api/v1/patients/{patient_id}/encounters")))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn add_vitals(
        &self,
        rt: &Runtime,
        encounter_id: Uuid,
        input: VitalsInput,
    ) -> Result<Vitals, String> {
        match self {
            Self::Local(s) => s
                .clinical
                .add_vitals(encounter_id, input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/encounters/{encounter_id}/vitals"),
                    &input,
                    None,
                ))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn create_note(
        &self,
        rt: &Runtime,
        encounter_id: Uuid,
        input: ClinicalNoteInput,
    ) -> Result<ClinicalNote, String> {
        match self {
            Self::Local(s) => s
                .clinical
                .create_note(encounter_id, input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/encounters/{encounter_id}/notes"),
                    &input,
                    None,
                ))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn sign_note(&self, rt: &Runtime, note_id: Uuid) -> Result<ClinicalNote, String> {
        match self {
            Self::Local(s) => s
                .clinical
                .sign_note(note_id, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(&format!("/api/v1/clinical-notes/{note_id}/sign"), &(), None))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn add_diagnosis(
        &self,
        rt: &Runtime,
        encounter_id: Uuid,
        input: DiagnosisInput,
    ) -> Result<Diagnosis, String> {
        match self {
            Self::Local(s) => s
                .clinical
                .add_diagnosis(encounter_id, input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/encounters/{encounter_id}/diagnoses"),
                    &input,
                    None,
                ))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn close_encounter(&self, rt: &Runtime, encounter_id: Uuid) -> Result<Encounter, String> {
        match self {
            Self::Local(s) => s
                .clinical
                .close_encounter(encounter_id, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/encounters/{encounter_id}/close"),
                    &(),
                    None,
                ))
                .map_err(|e| e.to_string()),
        }
    }
}
