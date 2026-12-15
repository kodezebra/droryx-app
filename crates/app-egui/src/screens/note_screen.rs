use crate::app::NotesApp;
use crate::components::status::status_badge;
use crate::components::{chip_toggle, field, form_grid_2};
use crate::screens::clinical_catalog::{
    has_csv_term, search_icd10, toggle_csv_term, ASSESSMENT_CHIPS, EXAM_CHIPS, ONSET_CHIPS,
    PLAN_CHIPS, SYMPTOMS,
};
use crate::screens::vitals_screen::compute_bmi;
use app_core::domain::clinical::{ClinicalNoteInput, DiagnosisInput};
use shared_ui::tokens::SPACING;
use uuid::Uuid;

fn append_line(target: &mut String, text: &str) {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return;
    }
    if target.trim().is_empty() {
        *target = trimmed.to_string();
    } else if !target.contains(trimmed) {
        target.push('\n');
        target.push_str(trimmed);
    }
}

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
                shared_ui::components::field_label(ui, "Quick symptoms");
                ui.horizontal_wrapped(|ui| {
                    for symptom in SYMPTOMS {
                        let active = has_csv_term(&self.clinic.n_subjective, symptom);
                        if chip_toggle(ui, symptom, active) {
                            toggle_csv_term(&mut self.clinic.n_subjective, symptom);
                        }
                    }
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for onset in ONSET_CHIPS {
                        let active = has_csv_term(&self.clinic.n_subjective, onset);
                        if chip_toggle(ui, onset, active) {
                            toggle_csv_term(&mut self.clinic.n_subjective, onset);
                        }
                    }
                });
                ui.add_space(6.0);
                soap_field(
                    ui,
                    "Subjective",
                    &mut self.clinic.n_subjective,
                    "Presenting complaint, history…",
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    shared_ui::components::field_label(ui, "Quick exam findings");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(v) = detail.vitals.last() {
                            if shared_ui::components::quiet_compact(ui, "Pull vitals").clicked() {
                                let mut parts = Vec::new();
                                if let Some(t) = v.temperature {
                                    parts.push(format!("T {t}°C"));
                                }
                                if let (Some(s), Some(d)) =
                                    (v.blood_pressure_systolic, v.blood_pressure_diastolic)
                                {
                                    parts.push(format!("BP {s}/{d}"));
                                }
                                if let Some(p) = v.pulse {
                                    parts.push(format!("HR {p}"));
                                }
                                if let Some(r) = v.respiratory_rate {
                                    parts.push(format!("RR {r}"));
                                }
                                if let Some(s) = v.spo2 {
                                    parts.push(format!("SpO2 {s}%"));
                                }
                                if let Some(bmi) = compute_bmi(v.weight, v.height) {
                                    parts.push(format!("BMI {bmi:.1}"));
                                }
                                append_line(&mut self.clinic.n_objective, &parts.join(", "));
                            }
                        }
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    for phrase in EXAM_CHIPS {
                        let active = has_csv_term(&self.clinic.n_objective, phrase);
                        if chip_toggle(ui, phrase, active) {
                            toggle_csv_term(&mut self.clinic.n_objective, phrase);
                        }
                    }
                });
                ui.add_space(6.0);
                soap_field(
                    ui,
                    "Objective",
                    &mut self.clinic.n_objective,
                    "Examination findings, vitals review…",
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    shared_ui::components::field_label(ui, "Quick assessment framing");
                    if !detail.diagnoses.is_empty() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if shared_ui::components::quiet_compact(ui, "Pull diagnoses").clicked()
                            {
                                let summary = detail
                                    .diagnoses
                                    .iter()
                                    .map(|d| format!("{} — {}", d.icd10_code, d.description))
                                    .collect::<Vec<_>>()
                                    .join("; ");
                                append_line(&mut self.clinic.n_assessment, &summary);
                            }
                        });
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    for phrase in ASSESSMENT_CHIPS {
                        let active = self.clinic.n_assessment.contains(phrase);
                        if chip_toggle(ui, phrase, active) {
                            append_line(&mut self.clinic.n_assessment, phrase);
                        }
                    }
                });
                ui.add_space(6.0);
                soap_field(
                    ui,
                    "Assessment",
                    &mut self.clinic.n_assessment,
                    "Impression…",
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    shared_ui::components::field_label(ui, "Quick plan phrases");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if (!self.clinic.rx_items.is_empty() || !detail.prescriptions.is_empty())
                            && shared_ui::components::quiet_compact(ui, "Pull Rx").clicked()
                        {
                            let mut lines = Vec::new();
                            for item in &self.clinic.rx_items {
                                let name = self
                                    .clinic
                                    .medicines
                                    .iter()
                                    .find(|m| m.medicine.id == item.medicine_id)
                                    .map(|m| m.medicine.name.as_str())
                                    .unwrap_or("Medicine");
                                lines.push(format!(
                                    "{name} {} {} {} {}",
                                    item.dose, item.route, item.frequency, item.duration
                                ));
                            }
                            if lines.is_empty() {
                                for rx in &detail.prescriptions {
                                    lines.push(format!("Rx {}", rx.prescription_number));
                                }
                            }
                            append_line(&mut self.clinic.n_plan, &lines.join("; "));
                        }
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    for phrase in PLAN_CHIPS {
                        let active = has_csv_term(&self.clinic.n_plan, phrase);
                        if chip_toggle(ui, phrase, active) {
                            toggle_csv_term(&mut self.clinic.n_plan, phrase);
                        }
                    }
                });
                ui.add_space(6.0);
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
                field(
                    ui,
                    "Search diagnosis (type everyday term or code)",
                    &mut self.clinic.d_query,
                    "e.g. malaria, high bp, sore throat, uti…",
                    false,
                );
                let hits = search_icd10(&self.clinic.d_query);
                if !hits.is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for (code, title) in hits {
                            let active = self.clinic.d_code.eq_ignore_ascii_case(code);
                            let label = format!("{code} · {title}");
                            if chip_toggle(ui, &label, active) {
                                self.clinic.d_code = code.to_string();
                                self.clinic.d_description = title.to_string();
                            }
                        }
                    });
                }
                ui.add_space(4.0);
                shared_ui::components::caption(
                    ui,
                    "Pick a match above to fill the code automatically, or type a custom ICD-10 code below.",
                );
                ui.add_space(6.0);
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
