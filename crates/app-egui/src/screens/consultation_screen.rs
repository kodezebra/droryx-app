use crate::app::{NotesApp, Screen};
use crate::components::empty_hint;
use crate::components::status::status_badge;
use app_core::domain::clinical::{EncounterDetail, ENCOUNTER_CLOSED, NOTE_SIGNED};
use shared_ui::components as ui;
use shared_ui::tokens::SPACING;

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
            if ui::primary_button(ui, "Go to Queue").clicked() {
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
        let avail = ui.available_width();
        if avail >= 1150.0 {
            // Storyboard: persistent patient context on the left.
            egui_extras::StripBuilder::new(ui)
                .size(egui_extras::Size::exact(292.0))
                .size(egui_extras::Size::remainder())
                .cell_layout(egui::Layout::top_down(egui::Align::LEFT))
                .horizontal(|mut strip| {
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(SPACING.md as i8))
                            .show(ui, |ui| {
                                egui::ScrollArea::vertical().show(ui, |ui| {
                                    self.patient_storyboard(ui, &detail);
                                });
                            });
                    });
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(SPACING.md as i8))
                            .show(ui, |ui| {
                                self.consultation_work(ui, &detail);
                            });
                    });
                });
        } else if avail >= 850.0 {
            // Medium: context becomes a compact summary strip on top.
            self.patient_summary_strip(ui, &detail);
            ui.add_space(12.0);
            self.consultation_work(ui, &detail);
        } else {
            egui::CollapsingHeader::new("Patient summary")
                .default_open(true)
                .show(ui, |ui| {
                    self.patient_storyboard(ui, &detail);
                });
            ui.add_space(12.0);
            self.consultation_work(ui, &detail);
        }
    }

    /// Epic-Storyboard-style persistent patient context column.
    fn patient_storyboard(&mut self, ui: &mut egui::Ui, detail: &EncounterDetail) {
        let patient = &detail.patient;
        crate::components::section_card(ui, |ui| {
            ui.label(ui::semibold(patient.full_name()).size(20.0));
            ui.add_space(2.0);
            ui.label(&patient.patient_number);
            ui.add_space(8.0);
            ui.label(format!(
                "Sex {} · Born {}",
                patient.sex,
                patient.date_of_birth.as_deref().unwrap_or("—")
            ));
            if let Some(blood) = &patient.blood_group {
                ui.label(format!("Blood group {blood}"));
            }
            if let Some(phone) = &patient.phone {
                ui.label(phone.clone());
            }
        });
        ui.add_space(12.0);
        if let Some(allergies) = &patient.allergies {
            if !allergies.is_empty() {
                let palette = shared_ui::theme::current(ui.ctx());
                let inner = (ui.available_width() - 2.0 * SPACING.lg - 2.0).max(0.0);
                egui::Frame::NONE
                    .fill(palette.surface.into())
                    .stroke(egui::Stroke::new(1.5, palette.danger))
                    .corner_radius(egui::CornerRadius::same(shared_ui::tokens::RADII.md as u8))
                    .inner_margin(egui::Margin::same(SPACING.lg as i8))
                    .show(ui, |ui| {
                        ui.set_width(inner);
                        ui.label(
                            egui::RichText::new("⚠ Allergies")
                                .strong()
                                .color(palette.danger),
                        );
                        ui.add_space(4.0);
                        ui.label(allergies.clone());
                    });
                ui.add_space(12.0);
            }
        }
        if let Some(chronic) = &patient.chronic_conditions {
            if !chronic.is_empty() {
                crate::components::section_card(ui, |ui| {
                    ui.label(ui::semibold("Chronic conditions"));
                    ui.add_space(4.0);
                    ui.label(chronic.clone());
                });
                ui.add_space(12.0);
            }
        }
        crate::components::section_card(ui, |ui| {
            ui.label(ui::semibold("Recent visits"));
            ui.add_space(6.0);
            if self.clinic.patient_encounters.is_empty() {
                ui.label("No other visits recorded.");
                return;
            }
            let encounters = self.clinic.patient_encounters.clone();
            for encounter in &encounters {
                let current = encounter.id == detail.encounter.id;
                ui.horizontal_wrapped(|ui| {
                    if current {
                        ui.label(egui::RichText::new(&encounter.encounter_number).strong());
                    } else {
                        ui.label(&encounter.encounter_number);
                    }
                    ui.label(encounter.started_at.format("%Y-%m-%d").to_string());
                    status_badge(ui, &encounter.status);
                });
                ui.add_space(6.0);
            }
        });
    }

    fn patient_summary_strip(&mut self, ui: &mut egui::Ui, detail: &EncounterDetail) {
        let patient = &detail.patient;
        crate::components::section_card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(ui::semibold(patient.full_name()).size(18.0));
                ui.label(&patient.patient_number);
                ui.label(format!(
                    "{} · {}",
                    patient.sex,
                    patient.date_of_birth.as_deref().unwrap_or("DOB —")
                ));
                if let Some(blood) = &patient.blood_group {
                    ui.label(format!("Blood {blood}"));
                }
                if let Some(allergies) = &patient.allergies {
                    if !allergies.is_empty() {
                        ui.label(
                            egui::RichText::new(format!("⚠ {allergies}"))
                                .color(ui.visuals().error_fg_color),
                        );
                    }
                }
            });
        });
    }

    fn consultation_work(&mut self, ui: &mut egui::Ui, detail: &EncounterDetail) {
        let closed = detail.encounter.status == ENCOUNTER_CLOSED;
        egui::ScrollArea::vertical().show(ui, |ui| {
            crate::components::page(ui, 820.0, |ui| {
                // Stage chips (athena-style encounter progress).
                crate::components::section_card(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let has_vitals = !detail.vitals.is_empty();
                        let has_signed = detail.notes.iter().any(|n| n.status == NOTE_SIGNED);
                        let has_rx = !detail.prescriptions.is_empty();
                        let has_labs = !detail.lab_orders.is_empty();
                        stage_chip(ui, "Triage done", has_vitals);
                        stage_chip(ui, "Note signed", has_signed);
                        stage_chip(ui, "Labs ordered", has_labs);
                        stage_chip(ui, "Prescription sent", has_rx);
                        stage_chip(ui, "Visit closed", closed);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            status_badge(ui, &detail.encounter.status);
                            ui.label(ui::semibold(&detail.encounter.encounter_number));
                        });
                    });
                });
                ui.add_space(12.0);
                self.vitals_section(ui, detail, closed);
                ui.add_space(12.0);
                self.notes_section(ui, detail, closed);
                ui.add_space(12.0);
                self.diagnoses_section(ui, detail, closed);
                ui.add_space(12.0);
                self.labs_section(ui, detail, closed);
                ui.add_space(12.0);
                self.prescription_section(ui, detail, closed);
                if !closed {
                    ui.add_space(16.0);
                    if ui::primary_button(ui, "Close visit").clicked() {
                        self.close_current_encounter();
                    }
                    ui::caption(
                        ui,
                        "Closing requires a signed note. Signed notes cannot be edited afterwards.",
                    );
                }
            });
        });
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

fn stage_chip(ui: &mut egui::Ui, label: &str, done: bool) {
    let palette = shared_ui::theme::current(ui.ctx());
    if done {
        shared_ui::components::badge(ui, &format!("✓ {label}"), palette.success);
    } else {
        shared_ui::components::badge(ui, label, palette.text_muted);
    }
}
