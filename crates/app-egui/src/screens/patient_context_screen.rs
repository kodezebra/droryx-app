use crate::app::{NotesApp, Screen};
use crate::components::date_picker::date_field;
use crate::components::status::status_badge;
use crate::components::time_picker::time_field;
use crate::components::{field, form_column, form_grid_2, section_card};
use app_core::domain::clinical::AppointmentInput;
use uuid::Uuid;

fn opt(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

impl NotesApp {
    /// Right-pane context: selected patient summary + actions, or the
    /// registration form when nothing is selected.
    pub(crate) fn patient_context(&mut self, ui: &mut egui::Ui) -> Option<Uuid> {
        let Some(patient) = self.clinic.selected_patient.clone() else {
            self.patient_register_form(ui);
            return None;
        };
        let mut open_visit: Option<Uuid> = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            section_card(ui, |ui| {
                ui.label(
                    shared_ui::components::semibold(format!(
                        "{} · {}",
                        patient.full_name(),
                        patient.patient_number
                    ))
                    .size(20.0),
                );
                ui.add_space(4.0);
                if let Some(allergies) = &patient.allergies {
                    if !allergies.is_empty() {
                        ui.label(
                            egui::RichText::new(format!("⚠ Allergies: {allergies}"))
                                .color(ui.visuals().error_fg_color),
                        );
                        ui.add_space(2.0);
                    }
                }
                let mut facts = format!(
                    "Sex {} · Born {}",
                    patient.sex,
                    patient.date_of_birth.as_deref().unwrap_or("—")
                );
                if let Some(blood) = &patient.blood_group {
                    facts.push_str(&format!(" · Blood {blood}"));
                }
                if let Some(chronic) = &patient.chronic_conditions {
                    if !chronic.is_empty() {
                        facts.push_str(&format!(" · Chronic: {chronic}"));
                    }
                }
                ui.label(facts);
                if let Some(phone) = &patient.phone {
                    ui.label(format!("Phone {phone}"));
                }
                if let Some(kin) = &patient.next_of_kin {
                    ui.label(format!(
                        "Next of kin {kin}{}",
                        patient
                            .next_of_kin_phone
                            .as_ref()
                            .map(|p| format!(" ({p})"))
                            .unwrap_or_default()
                    ));
                }
                ui.add_space(10.0);
                if shared_ui::components::primary_button(ui, "Add walk-in to queue").clicked() {
                    self.add_to_queue(patient.id);
                }
            });
            ui.add_space(12.0);

            section_card(ui, |ui| {
                ui.label(shared_ui::components::semibold("Book appointment"));
                ui.add_space(8.0);
                form_column(ui, 560.0, |ui| {
                    form_grid_2(ui, |cols| {
                        date_field(
                            &mut cols[0],
                            "Date",
                            &mut self.clinic.appt_date,
                            &mut self.clinic.appt_picker,
                            true,
                            "appt_picker",
                        );
                        time_field(
                            &mut cols[0],
                            "Time",
                            &mut self.clinic.appt_time,
                            &mut self.clinic.appt_time_picker,
                            false,
                            "appt_time_picker",
                        );
                        field(
                            &mut cols[1],
                            "Reason",
                            &mut self.clinic.appt_reason,
                            "Optional",
                            false,
                        );
                    });
                    ui.add_space(8.0);
                    if shared_ui::components::secondary_button(ui, "Book appointment").clicked() {
                        self.book_appointment(patient.id);
                    }
                });
            });
            ui.add_space(12.0);

            section_card(ui, |ui| {
                ui.label(shared_ui::components::semibold("Visits"));
                ui.add_space(6.0);
                if self.clinic.patient_encounters.is_empty() {
                    ui.label("No visits yet.");
                    return;
                }
                let encounters = self.clinic.patient_encounters.clone();
                for encounter in &encounters {
                    ui.horizontal(|ui| {
                        ui.label(&encounter.encounter_number);
                        ui.label(encounter.started_at.format("%Y-%m-%d %H:%M").to_string());
                        status_badge(ui, &encounter.status);
                        if shared_ui::components::secondary_compact(ui, "Open visit").clicked() {
                            open_visit = Some(encounter.id);
                        }
                    });
                    ui.add_space(6.0);
                }
            });
        });
        open_visit
    }

    fn add_to_queue(&mut self, patient_id: Uuid) {
        if let Some(view) = self.active_queue_entry(patient_id) {
            self.clinic.selected_queue_id = Some(view.entry.id);
            self.status = format!(
                "Already in today's queue — {} since {}.",
                view.entry.status,
                view.entry.created_at.format("%H:%M")
            );
            self.screen = Screen::Queue;
            return;
        }
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        match adapter.create_queue(&self.rt, patient_id) {
            Ok(_) => {
                self.status = "Patient added to today's queue.".into();
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Could not add to queue: {message}"),
        }
    }

    fn book_appointment(&mut self, patient_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let input = AppointmentInput {
            patient_id,
            appointment_date: self.clinic.appt_date.trim().to_string(),
            appointment_time: opt(&self.clinic.appt_time.clone()),
            reason: opt(&self.clinic.appt_reason.clone()),
        };
        match adapter.create_appointment(&self.rt, input) {
            Ok(_) => {
                self.status = "Appointment booked.".into();
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Could not book appointment: {message}"),
        }
    }
}
