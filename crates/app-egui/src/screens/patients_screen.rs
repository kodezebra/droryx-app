use crate::app::{NotesApp, Screen};
use crate::components::date_picker::date_field;
use crate::components::status::status_badge;
use crate::components::table::{
    cell_pad, data_table, fixed, flex, header_label, HEADER_HEIGHT, ROW_HEIGHT,
};
use crate::components::time_picker::time_field;
use crate::components::{
    empty_hint, field, form_column, form_grid_2, pane_left_width, section_card, wide_enough,
};
use app_core::domain::clinical::AppointmentInput;
use app_core::domain::patients::Patient;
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
    pub(crate) fn select_patient(&mut self, patient: Patient) {
        self.clinic.selected_patient = Some(patient.clone());
        if let Some(adapter) = self.adapter.clone() {
            match adapter.list_patient_encounters(&self.rt, patient.id) {
                Ok(encounters) => self.clinic.patient_encounters = encounters,
                Err(message) => {
                    self.status = format!("Could not load visits: {message}");
                    self.clinic.patient_encounters = Vec::new();
                }
            }
        }
    }

    pub fn show_patients(&mut self, ui: &mut egui::Ui) {
        if !self.ensure_connected(ui) {
            return;
        }
        // Search row.
        let mut refresh = false;
        ui.horizontal(|ui| {
            let response = shared_ui::components::text_field(
                ui,
                &mut self.clinic.patient_search,
                "Search name, number or phone…",
                340.0,
            );
            if response.changed() {
                // Type-ahead: fetch on the background thread now.
                self.wake_patient_poll();
            }
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                refresh = true;
            }
            if shared_ui::components::secondary_button(ui, "Search").clicked() {
                refresh = true;
            }
            if shared_ui::components::quiet_button(ui, "Refresh").clicked() {
                refresh = true;
            }
        });
        if refresh {
            self.needs_refresh = true;
            self.load_clinic();
        }
        ui.add_space(8.0);

        let mut open_visit: Option<Uuid> = None;
        if wide_enough(ui, 900.0) {
            // Inline strip: one outer closure owns `self`, the cells
            // borrow it sequentially (two separate pane closures would
            // both need &mut self at once).
            let left_w = pane_left_width(ui.available_width(), 420.0);
            egui_extras::StripBuilder::new(ui)
                .size(egui_extras::Size::exact(left_w))
                .size(egui_extras::Size::remainder())
                .cell_layout(egui::Layout::top_down(egui::Align::LEFT))
                .horizontal(|mut strip| {
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                if let Some(patient) = self.patients_table(ui, f32::INFINITY) {
                                    self.select_patient(patient);
                                }
                            });
                    });
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                open_visit = self.patient_context(ui);
                            });
                    });
                });
        } else {
            // Narrow window: table on top, context below. No sideways
            // scrolling — the table's flex column shrinks instead.
            if let Some(patient) = self.patients_table(ui, 300.0) {
                self.select_patient(patient);
            }
            ui.add_space(12.0);
            open_visit = self.patient_context(ui);
        }
        if let Some(encounter_id) = open_visit {
            self.clinic.selected_encounter_id = Some(encounter_id);
            self.reload_encounter();
            self.screen = Screen::Consultation;
        }
    }

    /// Patients worklist table. Returns the patient whose Details
    /// button was clicked, if any.
    fn patients_table(&mut self, ui: &mut egui::Ui, max_height: f32) -> Option<Patient> {
        ui.label(
            shared_ui::components::semibold(format!("Patients ({})", self.clinic.patients.len()))
                .size(18.0),
        );
        ui.add_space(6.0);
        if self.clinic.patients.is_empty() {
            empty_hint(ui, "No patients found. Register the first patient on the right — only name and sex are required.");
            return None;
        }
        let patients = self.clinic.patients.clone();
        let mut selected: Option<Patient> = None;
        data_table(ui)
            .column(flex())
            .column(fixed(88.0))
            .column(fixed(104.0))
            .max_scroll_height(max_height)
            .header(HEADER_HEIGHT, |mut header| {
                header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Patient")));
                header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Blood")));
                header.col(|ui| cell_pad(ui, |ui| header_label(ui, "")));
            })
            .body(|mut body| {
                for patient in &patients {
                    let captured = patient.clone();
                    body.row(ROW_HEIGHT, |mut row| {
                        row.col(|ui| {
                            cell_pad(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(patient.full_name()).strong());
                                    let mut sub = patient.patient_number.clone();
                                    if patient.allergies.as_deref().is_some_and(|a| !a.is_empty()) {
                                        sub.push_str("  ·  ⚠ allergy");
                                    }
                                    ui.label(
                                        egui::RichText::new(sub)
                                            .small()
                                            .color(ui.visuals().weak_text_color()),
                                    );
                                });
                            });
                        });
                        row.col(|ui| {
                            cell_pad(ui, |ui| {
                                ui.label(patient.blood_group.as_deref().unwrap_or("—"));
                            });
                        });
                        row.col(|ui| {
                            cell_pad(ui, |ui| {
                                if shared_ui::components::secondary_compact(ui, "Details").clicked()
                                {
                                    selected = Some(captured.clone());
                                }
                            });
                        });
                    });
                }
            });
        selected
    }

    /// Right-pane context: selected patient summary + actions, or the
    /// registration form when nothing is selected.
    fn patient_context(&mut self, ui: &mut egui::Ui) -> Option<Uuid> {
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
