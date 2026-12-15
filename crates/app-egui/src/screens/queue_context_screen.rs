use crate::app::NotesApp;
use crate::components::section_card;
use app_core::domain::clinical::{Encounter, QUEUE_CALLED, QUEUE_WAITING};
use uuid::Uuid;

impl NotesApp {
    /// Right pane: selected entry actions + today's appointments.
    pub(crate) fn queue_context(&mut self, ui: &mut egui::Ui) -> Option<Encounter> {
        let mut started: Option<Encounter> = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            if let Some(patient) = self.clinic.selected_patient.clone() {
                section_card(ui, |ui| {
                    ui.label(shared_ui::components::semibold("Walk-in"));
                    ui.add_space(4.0);
                    ui.label(format!(
                        "{} ({})",
                        patient.full_name(),
                        patient.patient_number
                    ));
                    ui.add_space(8.0);
                    if shared_ui::components::primary_button(ui, "Add to today's queue").clicked() {
                        let id = patient.id;
                        if let Some(view) = self.active_queue_entry(id) {
                            self.clinic.selected_queue_id = Some(view.entry.id);
                            self.status =
                                "Patient is already in today's queue (selected below).".into();
                            return;
                        }
                        if let Some(adapter) = self.adapter.clone() {
                            match adapter.create_queue(&self.rt, id) {
                                Ok(_) => {
                                    self.status = "Walk-in added to today's queue.".into();
                                    self.needs_refresh = true;
                                }
                                Err(message) => {
                                    self.status = format!("Could not add to queue: {message}")
                                }
                            }
                        }
                    }
                });
                ui.add_space(12.0);
            }

            let selected = self
                .clinic
                .selected_queue_id
                .and_then(|id| self.clinic.queue.iter().find(|v| v.entry.id == id).cloned());
            section_card(ui, |ui| {
                ui.label(shared_ui::components::semibold("Selected patient"));
                ui.add_space(6.0);
                match &selected {
                    None => {
                        ui.label(
                            "Pick Details on a queue row for call / cancel / no-show actions.",
                        );
                    }
                    Some(view) => {
                        ui.label(egui::RichText::new(&view.patient_name).strong());
                        ui.label(format!(
                            "{} · {} · {} · arrived {}",
                            view.patient_number,
                            view.entry.priority,
                            view.entry.status,
                            view.entry.created_at.format("%H:%M")
                        ));
                        ui.add_space(10.0);
                        let active =
                            view.entry.status == QUEUE_WAITING || view.entry.status == QUEUE_CALLED;
                        ui.horizontal_wrapped(|ui| {
                            if view.entry.status == QUEUE_WAITING
                                && shared_ui::components::secondary_button(ui, "Call patient")
                                    .clicked()
                            {
                                self.queue_call(view.entry.id);
                            }
                            if active
                                && shared_ui::components::primary_button(ui, "Start visit")
                                    .clicked()
                            {
                                started = self.start_entry(view.entry.id);
                            }
                            if active && shared_ui::components::quiet_button(ui, "Cancel").clicked()
                            {
                                self.queue_end(view.entry.id, "CANCELLED");
                            }
                            if active
                                && shared_ui::components::quiet_button(ui, "No-show").clicked()
                            {
                                self.queue_end(view.entry.id, "NO_SHOW");
                            }
                        });
                    }
                }
            });
            ui.add_space(12.0);
            self.appointments_section(ui);
        });
        started
    }

    fn queue_end(&mut self, id: Uuid, status: &str) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        match adapter.end_queue(&self.rt, id, status) {
            Ok(_) => {
                self.status = format!("Queue entry {}.", status.to_lowercase());
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Queue action failed: {message}"),
        }
    }
}
