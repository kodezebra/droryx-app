use crate::app::{NotesApp, Screen};
use crate::components::status::{priority_badge, status_badge};
use crate::components::table::{
    cell_pad, data_table, fixed, flex, header_label, HEADER_HEIGHT, ROW_HEIGHT,
};
use crate::components::{empty_hint, form_column, pane_left_width, section_card, wide_enough};
use app_core::domain::clinical::{Encounter, QUEUE_CALLED, QUEUE_IN_PROGRESS, QUEUE_WAITING};
use uuid::Uuid;

impl NotesApp {
    /// Today's active queue entry for a patient, if already queued.
    pub(crate) fn active_queue_entry(
        &self,
        patient_id: Uuid,
    ) -> Option<app_core::domain::clinical::QueueEntryView> {
        self.clinic
            .queue
            .iter()
            .find(|v| {
                v.entry.patient_id == patient_id
                    && matches!(
                        v.entry.status.as_str(),
                        QUEUE_WAITING | QUEUE_CALLED | QUEUE_IN_PROGRESS
                    )
            })
            .cloned()
    }

    pub fn show_queue(&mut self, ui: &mut egui::Ui) {
        if !self.ensure_connected(ui) {
            return;
        }
        ui.heading("Queue");
        ui.add_space(8.0);
        let mut started: Option<Encounter> = None;
        if wide_enough(ui, 900.0) {
            let left_w = pane_left_width(ui.available_width(), 560.0);
            egui_extras::StripBuilder::new(ui)
                .size(egui_extras::Size::exact(left_w))
                .size(egui_extras::Size::remainder())
                .cell_layout(egui::Layout::top_down(egui::Align::LEFT))
                .horizontal(|mut strip| {
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                self.queue_table(ui, f32::INFINITY);
                            });
                    });
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                started = self.queue_context(ui);
                            });
                    });
                });
        } else {
            self.queue_table(ui, 320.0);
            ui.add_space(12.0);
            form_column(ui, 640.0, |ui| {
                started = self.queue_context(ui);
            });
        }
        if let Some(encounter) = started {
            self.clinic.selected_encounter_id = Some(encounter.id);
            self.reload_encounter();
            self.status = format!("Visit {} started.", encounter.encounter_number);
            self.needs_refresh = true;
            self.screen = Screen::Consultation;
        }
    }

    /// Today's queue table. Direct primary action per row (Call /
    /// Start / Open); Details selects the entry for the side pane.
    fn queue_table(&mut self, ui: &mut egui::Ui, max_height: f32) {
        ui.label(
            shared_ui::components::semibold(format!("Today's queue ({})", self.clinic.queue.len()))
                .size(18.0),
        );
        ui.add_space(6.0);
        if self.clinic.queue.is_empty() {
            empty_hint(ui, "No patients in today's queue. Add a walk-in from Patients, or check in an appointment on the right.");
            return;
        }
        shared_ui::components::text_field(
            ui,
            &mut self.clinic.queue_filter,
            "Filter by patient name or number…",
            300.0,
        );
        ui.add_space(6.0);
        let needle = self.clinic.queue_filter.trim().to_lowercase();
        let queue: Vec<_> = self
            .clinic
            .queue
            .iter()
            .filter(|v| {
                needle.is_empty()
                    || v.patient_name.to_lowercase().contains(&needle)
                    || v.patient_number.to_lowercase().contains(&needle)
            })
            .cloned()
            .collect();
        let mut select: Option<Uuid> = None;
        let mut start_id: Option<Uuid> = None;
        let mut call_id: Option<Uuid> = None;
        let mut open_encounter: Option<Uuid> = None;
        data_table(ui)
            .column(flex())
            .column(fixed(108.0))
            .column(fixed(132.0))
            .column(fixed(64.0))
            .column(fixed(168.0))
            .max_scroll_height(max_height)
            .header(HEADER_HEIGHT, |mut header| {
                header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Patient")));
                header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Priority")));
                header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Status")));
                header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Time")));
                header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Action")));
            })
            .body(|mut body| {
                for view in &queue {
                    let entry = &view.entry;
                    body.row(ROW_HEIGHT, |mut row| {
                        row.col(|ui| {
                            cell_pad(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(&view.patient_name).strong());
                                    ui.label(
                                        egui::RichText::new(&view.patient_number)
                                            .small()
                                            .color(ui.visuals().weak_text_color()),
                                    );
                                });
                            });
                        });
                        row.col(|ui| {
                            cell_pad(ui, |ui| {
                                priority_badge(ui, &entry.priority);
                            });
                        });
                        row.col(|ui| {
                            cell_pad(ui, |ui| {
                                status_badge(ui, &entry.status);
                            });
                        });
                        row.col(|ui| {
                            cell_pad(ui, |ui| {
                                ui.label(entry.created_at.format("%H:%M").to_string());
                            })
                        });
                        row.col(|ui| {
                            cell_pad(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    match entry.status.as_str() {
                                        QUEUE_WAITING => {
                                            if shared_ui::components::quiet_compact(ui, "Call")
                                                .clicked()
                                            {
                                                call_id = Some(entry.id);
                                            }
                                            if shared_ui::components::primary_compact(ui, "Start")
                                                .clicked()
                                            {
                                                start_id = Some(entry.id);
                                            }
                                        }
                                        QUEUE_CALLED => {
                                            if shared_ui::components::primary_compact(ui, "Start")
                                                .clicked()
                                            {
                                                start_id = Some(entry.id);
                                            }
                                        }
                                        QUEUE_IN_PROGRESS
                                            if shared_ui::components::primary_compact(
                                                ui, "Open",
                                            )
                                            .clicked() =>
                                        {
                                            open_encounter = entry.encounter_id;
                                        }
                                        _ => {}
                                    }
                                    if shared_ui::components::quiet_compact(ui, "Details").clicked()
                                    {
                                        select = Some(entry.id);
                                    }
                                });
                            });
                        });
                    });
                }
            });
        if let Some(id) = select {
            self.clinic.selected_queue_id = Some(id);
        }
        if let Some(id) = call_id {
            self.queue_call(id);
        }
        if let Some(id) = start_id {
            // Handled by caller through selected entry start below:
            // start immediately and switch screens.
            if let Some(encounter) = self.start_entry(id) {
                self.clinic.selected_encounter_id = Some(encounter.id);
                self.reload_encounter();
                self.status = format!("Visit {} started.", encounter.encounter_number);
                self.needs_refresh = true;
                self.screen = Screen::Consultation;
            }
        }
        if let Some(encounter_id) = open_encounter {
            self.clinic.selected_encounter_id = Some(encounter_id);
            self.reload_encounter();
            self.screen = Screen::Consultation;
        }
    }

    fn start_entry(&mut self, id: Uuid) -> Option<Encounter> {
        let adapter = self.adapter.clone()?;
        match adapter.start_queue(&self.rt, id) {
            Ok(encounter) => Some(encounter),
            Err(message) => {
                self.status = format!("Could not start visit: {message}");
                None
            }
        }
    }

    fn queue_call(&mut self, id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        match adapter.call_queue(&self.rt, id) {
            Ok(_) => self.needs_refresh = true,
            Err(message) => self.status = format!("Call failed: {message}"),
        }
    }

    /// Right pane: selected entry actions + today's appointments.
    fn queue_context(&mut self, ui: &mut egui::Ui) -> Option<Encounter> {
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
