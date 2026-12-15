use crate::app::NotesApp;
use crate::components::section_card;
use uuid::Uuid;

impl NotesApp {
    pub(crate) fn appointments_section(&mut self, ui: &mut egui::Ui) {
        section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold(
                "Today's booked appointments",
            ));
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
                ui.horizontal_wrapped(|ui| {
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
                ui.add_space(8.0);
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
        });
    }
}
