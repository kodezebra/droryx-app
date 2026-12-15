use crate::app::NotesApp;
use crate::components::status::status_badge;
use crate::components::{field, form_grid_2};
use app_core::domain::clinical::{ClinicalNoteInput, DiagnosisInput};
use shared_ui::tokens::SPACING;
use uuid::Uuid;

fn soap_field(ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = SPACING.xs;
        shared_ui::components::field_label(ui, label);
        shared_ui::components::text_area(ui, value, hint, 64.0);
    });
}

impl NotesApp {
    pub(crate) fn notes_section(
        &mut self,
        ui: &mut egui::Ui,
        detail: &app_core::domain::clinical::EncounterDetail,
        closed: bool,
    ) {
        crate::components::section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Clinical note (SOAP)"));
            ui.add_space(6.0);
            let mut sign_id: Option<Uuid> = None;
            for note in &detail.notes {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        status_badge(ui, &note.status);
                        ui.label(note.created_at.format("%Y-%m-%d %H:%M").to_string());
                    });
                    for (label, text) in [
                        ("Subjective", &note.subjective),
                        ("Objective", &note.objective),
                        ("Assessment", &note.assessment),
                        ("Plan", &note.plan),
                    ] {
                        if !text.trim().is_empty() {
                            ui.label(format!("{label}: {text}"));
                        }
                    }
                    if note.status == "DRAFT"
                        && !closed
                        && shared_ui::components::primary_compact(ui, "Sign note").clicked()
                    {
                        sign_id = Some(note.id);
                    }
                });
                ui.add_space(6.0);
            }
            if detail.notes.is_empty() {
                ui.label("No notes yet.");
            }
            if sign_id.is_some() {
                if let (Some(adapter), Some(id)) = (self.adapter.clone(), sign_id) {
                    match adapter.sign_note(&self.rt, id) {
                        Ok(_) => {
                            self.status = "Note signed.".into();
                            self.reload_encounter();
                        }
                        Err(message) => self.status = format!("Sign failed: {message}"),
                    }
                }
                return;
            }
            if !closed {
                ui.add_space(10.0);
                soap_field(
                    ui,
                    "Subjective",
                    &mut self.clinic.n_subjective,
                    "Presenting complaint, history…",
                );
                ui.add_space(10.0);
                soap_field(
                    ui,
                    "Objective",
                    &mut self.clinic.n_objective,
                    "Examination findings, vitals review…",
                );
                ui.add_space(10.0);
                soap_field(
                    ui,
                    "Assessment",
                    &mut self.clinic.n_assessment,
                    "Impression…",
                );
                ui.add_space(10.0);
                soap_field(
                    ui,
                    "Plan",
                    &mut self.clinic.n_plan,
                    "Treatment, follow-up instructions…",
                );
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if shared_ui::components::primary_button(ui, "Save draft note").clicked() {
                        self.save_note();
                    }
                });
            }
        });
    }

    fn save_note(&mut self) {
        let (Some(adapter), Some(encounter_id)) =
            (self.adapter.clone(), self.clinic.selected_encounter_id)
        else {
            return;
        };
        let input = ClinicalNoteInput {
            subjective: self.clinic.n_subjective.clone(),
            objective: self.clinic.n_objective.clone(),
            assessment: self.clinic.n_assessment.clone(),
            plan: self.clinic.n_plan.clone(),
        };
        match adapter.create_note(&self.rt, encounter_id, input) {
            Ok(_) => {
                self.clinic.clear_note_form();
                self.status = "Draft note saved. Sign it when ready.".into();
                self.reload_encounter();
            }
            Err(message) => self.status = format!("Save note failed: {message}"),
        }
    }

    pub(crate) fn diagnoses_section(
        &mut self,
        ui: &mut egui::Ui,
        detail: &app_core::domain::clinical::EncounterDetail,
        closed: bool,
    ) {
        crate::components::section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Diagnoses (ICD-10)"));
            ui.add_space(6.0);
            for diagnosis in &detail.diagnoses {
                ui.label(format!(
                    "{} — {} ({})",
                    diagnosis.icd10_code, diagnosis.description, diagnosis.diagnosis_type
                ));
                ui.add_space(2.0);
            }
            if detail.diagnoses.is_empty() {
                ui.label("No diagnoses yet.");
            }
            if !closed {
                ui.add_space(10.0);
                form_grid_2(ui, |cols| {
                    field(
                        &mut cols[0],
                        "ICD-10 code",
                        &mut self.clinic.d_code,
                        "e.g. J06.9",
                        true,
                    );
                    field(
                        &mut cols[1],
                        "Description",
                        &mut self.clinic.d_description,
                        "e.g. Acute upper respiratory infection",
                        true,
                    );
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.clinic.d_primary, "Primary diagnosis");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if shared_ui::components::secondary_button(ui, "Add diagnosis").clicked() {
                            self.add_diagnosis();
                        }
                    });
                });
            }
        });
    }

    fn add_diagnosis(&mut self) {
        let (Some(adapter), Some(encounter_id)) =
            (self.adapter.clone(), self.clinic.selected_encounter_id)
        else {
            return;
        };
        let input = DiagnosisInput {
            icd10_code: self.clinic.d_code.clone(),
            description: self.clinic.d_description.clone(),
            diagnosis_type: Some(
                if self.clinic.d_primary {
                    "PRIMARY"
                } else {
                    "SECONDARY"
                }
                .to_string(),
            ),
        };
        match adapter.add_diagnosis(&self.rt, encounter_id, input) {
            Ok(_) => {
                self.clinic.d_code.clear();
                self.clinic.d_description.clear();
                self.status = "Diagnosis added.".into();
                self.reload_encounter();
            }
            Err(message) => self.status = format!("Add diagnosis failed: {message}"),
        }
    }
}
