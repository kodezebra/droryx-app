use crate::app::{NotesApp, Screen};
use crate::components::status::{priority_badge, status_badge};
use crate::components::table::{
    cell_pad, data_table, fixed, flex, header_label, header_label_right, link_cell, table_empty,
    table_toolbar, text_cell, HEADER_HEIGHT, ROW_HEIGHT,
};
use crate::components::{
    empty_hint, form_column, pane_left_width, section_card, wide_enough, PANE_BREAKPOINT,
};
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
        let mut started: Option<Encounter> = None;
        if wide_enough(ui, PANE_BREAKPOINT) {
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
        let selected_id = self.clinic.selected_queue_id;
        let mut select: Option<Uuid> = None;
        let mut start_id: Option<Uuid> = None;
        let mut open_encounter: Option<Uuid> = None;
        let total = self.clinic.queue.len();
        section_card(ui, |ui| {
            table_toolbar(
                ui,
                &format!("Today's queue ({total})"),
                &mut self.clinic.queue_filter,
                "Filter name or number…",
            );
            if self.clinic.queue.is_empty() {
                empty_hint(ui, "No patients in today's queue. Add a walk-in from Patients, or check in an appointment on the right.");
                return;
            }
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
            if queue.is_empty() {
                table_empty(ui, "No patients match this filter.");
                return;
            }
            data_table(ui)
                .column(flex().at_least(150.0))
                .column(fixed(92.0))
                .column(fixed(112.0))
                .column(fixed(64.0))
                .column(fixed(92.0))
                .max_scroll_height(max_height)
                .header(HEADER_HEIGHT, |mut header| {
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Patient")));
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Priority")));
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Status")));
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Time")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "Action")));
                })
                .body(|mut body| {
                    for view in &queue {
                        let entry = &view.entry;
                        let is_selected = selected_id == Some(entry.id);
                        let tip = format!(
                            "{} · {} · {}",
                            view.patient_name, view.patient_number, entry.status
                        );
                        body.row(ROW_HEIGHT, |mut row| {
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    if link_cell(ui, &view.patient_name, is_selected, &tip) {
                                        select = Some(entry.id);
                                    }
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
                                    text_cell(
                                        ui,
                                        &entry.created_at.format("%H:%M").to_string(),
                                        false,
                                    );
                                })
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| match entry.status.as_str() {
                                            QUEUE_WAITING | QUEUE_CALLED => {
                                                if shared_ui::components::primary_compact(
                                                    ui, "Start",
                                                )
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
                                        },
                                    );
                                });
                            });
                        });
                    }
                });
        });
        if let Some(id) = select {
            self.clinic.selected_queue_id = Some(id);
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

    pub(crate) fn start_entry(&mut self, id: Uuid) -> Option<Encounter> {
        let adapter = self.adapter.clone()?;
        match adapter.start_queue(&self.rt, id) {
            Ok(encounter) => Some(encounter),
            Err(message) => {
                self.status = format!("Could not start visit: {message}");
                None
            }
        }
    }

    pub(crate) fn queue_call(&mut self, id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        match adapter.call_queue(&self.rt, id) {
            Ok(_) => self.needs_refresh = true,
            Err(message) => self.status = format!("Call failed: {message}"),
        }
    }
}
