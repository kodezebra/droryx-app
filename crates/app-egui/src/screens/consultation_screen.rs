use crate::app::{NotesApp, Screen};
use crate::components::{empty_hint, label_row};
use crate::screens::clinic_state::{parse_opt_f64, parse_opt_i64};
use app_core::domain::clinical::{VitalsInput, ENCOUNTER_CLOSED};

impl NotesApp {
    pub fn show_consultation(&mut self, ui: &mut egui::Ui) {
        if !self.ensure_connected(ui) {
            return;
        }
        if self.clinic.selected_encounter_id.is_none() {
            ui.heading("Consultation");
            ui.add_space(8.0);
            empty_hint(
                ui,
                "No visit open. Start a visit from the Queue, or open one from a patient's Visits list.",
            );
            if shared_ui::components::primary_button(ui, "Go to Queue").clicked() {
                self.screen = Screen::Queue;
            }
            return;
        }
        if self.clinic.encounter_detail.is_none() {
            self.reload_encounter();
        }
        let Some(detail) = self.clinic.encounter_detail.clone() else {
            empty_hint(ui, "Could not load this visit.");
            return;
        };
        let encounter = detail.encounter.clone();
        let patient = detail.patient.clone();
        let closed = encounter.status == ENCOUNTER_CLOSED;

        egui::ScrollArea::vertical().show(ui, |ui| {
            // Patient header: identity + safety context first.
            shared_ui::components::card(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(shared_ui::components::semibold(patient.full_name()).size(18.0));
                    ui.label(&patient.patient_number);
                    ui.label(format!(
                        "{} · {}",
                        patient.sex,
                        patient.date_of_birth.as_deref().unwrap_or("DOB —")
                    ));
                    if let Some(blood) = &patient.blood_group {
                        ui.label(format!("Blood {blood}"));
                    }
                    ui.label(format!(
                        "{} · {}",
                        encounter.encounter_number, encounter.status
                    ));
                });
                if let Some(allergies) = &patient.allergies {
                    if !allergies.is_empty() {
                        ui.label(
                            egui::RichText::new(format!("⚠ Allergies: {allergies}"))
                                .color(ui.visuals().error_fg_color),
                        );
                    }
                }
                if let Some(chronic) = &patient.chronic_conditions {
                    if !chronic.is_empty() {
                        ui.label(format!("Chronic conditions: {chronic}"));
                    }
                }
            });
            ui.add_space(12.0);

            self.vitals_section(ui, &detail, closed);
            ui.add_space(12.0);
            self.notes_section(ui, &detail, closed);
            ui.add_space(12.0);
            self.diagnoses_section(ui, &detail, closed);
            ui.add_space(12.0);
            self.prescription_section(ui, &detail, closed);

            if !closed {
                ui.add_space(16.0);
                if shared_ui::components::primary_button(ui, "Close visit").clicked() {
                    self.close_current_encounter();
                }
                shared_ui::components::caption(
                    ui,
                    "Closing requires a signed note. Signed notes cannot be edited afterwards.",
                );
            }
        });
    }

    fn vitals_section(
        &mut self,
        ui: &mut egui::Ui,
        detail: &app_core::domain::clinical::EncounterDetail,
        closed: bool,
    ) {
        shared_ui::components::card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Vitals / triage"));
            ui.add_space(6.0);
            if let Some(latest) = detail.vitals.last() {
                let mut parts: Vec<String> = Vec::new();
                if let Some(t) = latest.temperature {
                    parts.push(format!("Temp {t}"));
                }
                if let (Some(s), Some(d)) = (
                    latest.blood_pressure_systolic,
                    latest.blood_pressure_diastolic,
                ) {
                    parts.push(format!("BP {s}/{d}"));
                }
                if let Some(p) = latest.pulse {
                    parts.push(format!("Pulse {p}"));
                }
                if let Some(r) = latest.respiratory_rate {
                    parts.push(format!("Resp {r}"));
                }
                if let Some(s) = latest.spo2 {
                    parts.push(format!("SpO2 {s}%"));
                }
                if let Some(w) = latest.weight {
                    parts.push(format!("Weight {w} kg"));
                }
                if let Some(h) = latest.height {
                    parts.push(format!("Height {h} cm"));
                }
                if let Some(g) = latest.blood_glucose {
                    parts.push(format!("Glucose {g}"));
                }
                if let Some(p) = latest.pain_score {
                    parts.push(format!("Pain {p}/10"));
                }
                ui.label(parts.join(" · "));
                ui.add_space(4.0);
            } else {
                ui.label("No vitals recorded for this visit yet.");
                ui.add_space(4.0);
            }
            if !closed {
                ui.horizontal_wrapped(|ui| {
                    label_row(ui, "Temp °C", &mut self.clinic.v_temp);
                    label_row(ui, "BP systolic", &mut self.clinic.v_bp_sys);
                    label_row(ui, "BP diastolic", &mut self.clinic.v_bp_dia);
                    label_row(ui, "Pulse", &mut self.clinic.v_pulse);
                    label_row(ui, "Resp rate", &mut self.clinic.v_rr);
                    label_row(ui, "SpO2 %", &mut self.clinic.v_spo2);
                    label_row(ui, "Weight kg", &mut self.clinic.v_weight);
                    label_row(ui, "Height cm", &mut self.clinic.v_height);
                    label_row(ui, "Glucose", &mut self.clinic.v_glucose);
                    label_row(ui, "Pain /10", &mut self.clinic.v_pain);
                });
                if shared_ui::components::secondary_button(ui, "Record vitals").clicked() {
                    self.record_vitals();
                }
            }
        });
    }

    fn record_vitals(&mut self) {
        let (Some(adapter), Some(encounter_id)) =
            (self.adapter.clone(), self.clinic.selected_encounter_id)
        else {
            return;
        };
        let c = &self.clinic;
        let input = VitalsInput {
            temperature: parse_opt_f64(&c.v_temp),
            blood_pressure_systolic: parse_opt_i64(&c.v_bp_sys),
            blood_pressure_diastolic: parse_opt_i64(&c.v_bp_dia),
            pulse: parse_opt_i64(&c.v_pulse),
            respiratory_rate: parse_opt_i64(&c.v_rr),
            spo2: parse_opt_i64(&c.v_spo2),
            weight: parse_opt_f64(&c.v_weight),
            height: parse_opt_f64(&c.v_height),
            blood_glucose: parse_opt_f64(&c.v_glucose),
            pain_score: parse_opt_i64(&c.v_pain),
        };
        match adapter.add_vitals(&self.rt, encounter_id, input) {
            Ok(_) => {
                self.clinic.clear_vitals_form();
                self.status = "Vitals recorded.".into();
                self.reload_encounter();
            }
            Err(message) => self.status = format!("Record vitals failed: {message}"),
        }
    }

    fn close_current_encounter(&mut self) {
        let (Some(adapter), Some(encounter_id)) =
            (self.adapter.clone(), self.clinic.selected_encounter_id)
        else {
            return;
        };
        match adapter.close_encounter(&self.rt, encounter_id) {
            Ok(_) => {
                self.status = "Visit closed.".into();
                self.reload_encounter();
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Close failed: {message}"),
        }
    }
}
