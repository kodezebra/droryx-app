use crate::app::{NotesApp, Screen};
use crate::components::table::{
    cell_pad, data_table, fixed, flex, header_label, header_label_right, link_cell, text_cell,
    HEADER_HEIGHT, ROW_HEIGHT,
};
use crate::components::{
    empty_hint, filter_field, pane_left_width, section_card, wide_enough, PANE_BREAKPOINT,
};
use app_core::domain::patients::Patient;
use uuid::Uuid;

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
            let response = filter_field(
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
        if wide_enough(ui, PANE_BREAKPOINT) {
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
        let mut selected: Option<Patient> = None;
        let selected_id = self.clinic.selected_patient.as_ref().map(|p| p.id);
        let patients = self.clinic.patients.clone();
        section_card(ui, |ui| {
            ui.label(
                shared_ui::components::semibold(format!("Patients ({})", patients.len()))
                    .size(16.0),
            );
            ui.add_space(shared_ui::tokens::SPACING.sm);
            if patients.is_empty() {
                empty_hint(ui, "No patients found. Register the first patient on the right — only name and sex are required.");
                return;
            }
            data_table(ui)
                .column(flex().at_least(180.0))
                .column(fixed(72.0))
                .column(fixed(96.0))
                .max_scroll_height(max_height)
                .header(HEADER_HEIGHT, |mut header| {
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Patient")));
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Blood")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "Action")));
                })
                .body(|mut body| {
                    for patient in &patients {
                        let captured = patient.clone();
                        let is_selected = selected_id == Some(patient.id);
                        let has_allergy =
                            patient.allergies.as_deref().is_some_and(|a| !a.is_empty());
                        let label = if has_allergy {
                            format!("{}  ⚠", patient.full_name())
                        } else {
                            patient.full_name()
                        };
                        let tip = if has_allergy {
                            format!(
                                "{} · {} · ⚠ Allergy: {}",
                                patient.full_name(),
                                patient.patient_number,
                                patient.allergies.as_deref().unwrap_or_default()
                            )
                        } else {
                            format!("{} · {}", patient.full_name(), patient.patient_number)
                        };
                        body.row(ROW_HEIGHT, |mut row| {
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    if link_cell(ui, &label, is_selected, &tip) {
                                        selected = Some(captured.clone());
                                    }
                                });
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    text_cell(
                                        ui,
                                        patient.blood_group.as_deref().unwrap_or("—"),
                                        false,
                                    );
                                });
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if shared_ui::components::secondary_compact(
                                                ui, "Details",
                                            )
                                            .clicked()
                                            {
                                                selected = Some(captured.clone());
                                            }
                                        },
                                    );
                                });
                            });
                        });
                    }
                });
        });
        selected
    }
}
