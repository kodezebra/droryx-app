use crate::app::{NotesApp, Screen};
use app_core::domain::clinical::{QUEUE_CALLED, QUEUE_IN_PROGRESS, QUEUE_WAITING};
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq)]
enum QueueAction {
    Call,
    Start,
    Cancel,
    NoShow,
    OpenEncounter,
}

impl NotesApp {
    pub fn show_queue(&mut self, ui: &mut egui::Ui) {
        if !self.ensure_connected(ui) {
            return;
        }
        ui.heading("Queue");
        ui.add_space(8.0);

        if let Some(patient) = &self.clinic.selected_patient {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "Selected patient: {} ({})",
                    patient.full_name(),
                    patient.patient_number
                ));
                if shared_ui::components::primary_button(ui, "Add walk-in to queue").clicked() {
                    let id = patient.id;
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
            ui.add_space(8.0);
        }

        let queue = self.clinic.queue.clone();
        if queue.is_empty() {
            ui.label("No patients in today's queue. Add a walk-in from Patients, or check in an appointment below.");
        } else {
            let mut action: Option<(Uuid, QueueAction, Option<Uuid>)> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for view in &queue {
                    let entry = &view.entry;
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&view.patient_name).strong());
                            ui.label(&view.patient_number);
                            ui.label(&entry.department);
                            ui.label(format!("{} · {}", entry.priority, entry.status));
                            ui.label(entry.created_at.format("%H:%M").to_string());
                        });
                        ui.horizontal(|ui| {
                            match entry.status.as_str() {
                                QUEUE_WAITING => {
                                    if shared_ui::components::secondary_compact(ui, "Call")
                                        .clicked()
                                    {
                                        action = Some((entry.id, QueueAction::Call, None));
                                    }
                                    if shared_ui::components::primary_compact(ui, "Start visit")
                                        .clicked()
                                    {
                                        action = Some((entry.id, QueueAction::Start, None));
                                    }
                                }
                                QUEUE_CALLED => {
                                    if shared_ui::components::primary_compact(ui, "Start visit")
                                        .clicked()
                                    {
                                        action = Some((entry.id, QueueAction::Start, None));
                                    }
                                }
                                QUEUE_IN_PROGRESS
                                    if shared_ui::components::primary_compact(
                                        ui,
                                        "Open consultation",
                                    )
                                    .clicked() =>
                                {
                                    action = Some((
                                        entry.id,
                                        QueueAction::OpenEncounter,
                                        entry.encounter_id,
                                    ));
                                }
                                _ => {}
                            }
                            if entry.status == QUEUE_WAITING || entry.status == QUEUE_CALLED {
                                if shared_ui::components::quiet_compact(ui, "Cancel").clicked() {
                                    action = Some((entry.id, QueueAction::Cancel, None));
                                }
                                if shared_ui::components::quiet_compact(ui, "No-show").clicked() {
                                    action = Some((entry.id, QueueAction::NoShow, None));
                                }
                            }
                        });
                    });
                    ui.add_space(6.0);
                }
            });
            if let Some((id, act, encounter_id)) = action {
                match act {
                    QueueAction::OpenEncounter => {
                        if let Some(encounter_id) = encounter_id {
                            self.clinic.selected_encounter_id = Some(encounter_id);
                            self.reload_encounter();
                            self.screen = Screen::Consultation;
                        }
                    }
                    QueueAction::Start => {
                        let Some(adapter) = self.adapter.clone() else {
                            return;
                        };
                        match adapter.start_queue(&self.rt, id) {
                            Ok(encounter) => {
                                self.clinic.selected_encounter_id = Some(encounter.id);
                                self.reload_encounter();
                                self.status =
                                    format!("Visit {} started.", encounter.encounter_number);
                                self.needs_refresh = true;
                                self.screen = Screen::Consultation;
                            }
                            Err(message) => {
                                self.status = format!("Could not start visit: {message}")
                            }
                        }
                    }
                    _ => self.queue_action(id, act),
                }
            }
        }

        ui.add_space(16.0);
        ui.label(shared_ui::components::semibold("Appointments").size(18.0));
        ui.add_space(8.0);
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let todays: Vec<_> = self
            .clinic
            .appointments
            .iter()
            .filter(|a| a.appointment_date == today && a.status == "BOOKED")
            .cloned()
            .collect();
        if todays.is_empty() {
            ui.label("No booked appointments for today.");
            return;
        }
        let mut check_in: Option<Uuid> = None;
        let mut cancel: Option<Uuid> = None;
        for appt in &todays {
            let name = self
                .clinic
                .patients
                .iter()
                .find(|p| p.id == appt.patient_id)
                .map(|p| p.full_name())
                .unwrap_or_else(|| "Patient".to_string());
            ui.horizontal(|ui| {
                ui.label(format!(
                    "{} {} — {}",
                    appt.appointment_time.as_deref().unwrap_or(""),
                    name,
                    appt.reason.as_deref().unwrap_or("")
                ));
                if shared_ui::components::primary_compact(ui, "Check in").clicked() {
                    check_in = Some(appt.id);
                }
                if shared_ui::components::quiet_compact(ui, "Cancel").clicked() {
                    cancel = Some(appt.id);
                }
            });
            ui.add_space(4.0);
        }
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        if let Some(id) = check_in {
            match adapter.check_in_appointment(&self.rt, id) {
                Ok(_) => {
                    self.status = "Appointment checked in to the queue.".into();
                    self.needs_refresh = true;
                }
                Err(message) => self.status = format!("Check-in failed: {message}"),
            }
        }
        if let Some(id) = cancel {
            match adapter.cancel_appointment(&self.rt, id) {
                Ok(_) => {
                    self.status = "Appointment cancelled.".into();
                    self.needs_refresh = true;
                }
                Err(message) => self.status = format!("Cancel failed: {message}"),
            }
        }
    }

    fn queue_action(&mut self, id: Uuid, action: QueueAction) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let result = match action {
            QueueAction::Call => adapter.call_queue(&self.rt, id),
            QueueAction::Cancel => adapter.end_queue(&self.rt, id, "CANCELLED"),
            QueueAction::NoShow => adapter.end_queue(&self.rt, id, "NO_SHOW"),
            QueueAction::Start | QueueAction::OpenEncounter => {
                Err("handled by the queue screen".to_string())
            }
        };
        match result {
            Ok(entry) => {
                self.status = format!("Queue entry is now {}.", entry.status);
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Queue action failed: {message}"),
        }
    }
}
