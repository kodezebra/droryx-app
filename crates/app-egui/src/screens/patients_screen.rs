use crate::app::{NotesApp, Screen};
use crate::components::{empty_hint, label_row};
use app_core::domain::clinical::AppointmentInput;
use app_core::domain::patients::{Patient, PatientInput};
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
    fn select_patient(&mut self, patient: Patient) {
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
        let mut refresh = false;
        ui.horizontal(|ui| {
            let response = shared_ui::components::text_field(
                ui,
                &mut self.clinic.patient_search,
                "Search name, number or phone…",
                320.0,
            );
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                refresh = true;
            }
            if shared_ui::components::secondary_button(ui, "Search").clicked() {
                refresh = true;
            }
        });
        if refresh {
            self.needs_refresh = true;
            self.load_clinic();
        }

        ui.add_space(12.0);
        self.patient_register_form(ui);
        ui.add_space(12.0);

        let patients = self.clinic.patients.clone();
        if patients.is_empty() {
            empty_hint(ui, "No patients found. Register the first patient above — only name and sex are required.");
            return;
        }
        let mut open_visit: Option<Uuid> = None;
        let mut add_queue: Option<Uuid> = None;
        let mut select: Option<Patient> = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for patient in &patients {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(patient.full_name()).strong());
                        ui.label(&patient.patient_number);
                        if let Some(blood) = &patient.blood_group {
                            ui.label(format!("Blood {blood}"));
                        }
                        if patient.allergies.as_deref().is_some_and(|a| !a.is_empty()) {
                            ui.label(
                                egui::RichText::new("Allergy recorded")
                                    .color(ui.visuals().error_fg_color),
                            );
                        }
                    });
                    let mut detail = String::new();
                    if let Some(phone) = &patient.phone {
                        detail.push_str(phone);
                    }
                    if let Some(dob) = &patient.date_of_birth {
                        if !detail.is_empty() {
                            detail.push_str(" · ");
                        }
                        detail.push_str(dob);
                    }
                    if !detail.is_empty() {
                        ui.label(detail);
                    }
                    ui.horizontal(|ui| {
                        if shared_ui::components::secondary_compact(ui, "Details").clicked() {
                            select = Some(patient.clone());
                        }
                        if shared_ui::components::quiet_compact(ui, "Add to queue").clicked() {
                            add_queue = Some(patient.id);
                        }
                    });
                });
                ui.add_space(6.0);
            }
        });
        if let Some(patient) = select {
            self.select_patient(patient);
        }
        if let Some(id) = add_queue {
            self.add_to_queue(id);
        }

        if let Some(patient) = self.clinic.selected_patient.clone() {
            ui.add_space(8.0);
            self.patient_detail(ui, &patient, &mut open_visit);
        }
        if let Some(encounter_id) = open_visit {
            self.clinic.selected_encounter_id = Some(encounter_id);
            self.reload_encounter();
            self.screen = Screen::Consultation;
        }
    }

    fn add_to_queue(&mut self, patient_id: Uuid) {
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

    fn patient_detail(
        &mut self,
        ui: &mut egui::Ui,
        patient: &Patient,
        open_visit: &mut Option<Uuid>,
    ) {
        shared_ui::components::card(ui, |ui| {
            ui.label(shared_ui::components::semibold(format!(
                "{} · {}",
                patient.full_name(),
                patient.patient_number
            )));
            ui.add_space(4.0);
            if let Some(allergies) = &patient.allergies {
                if !allergies.is_empty() {
                    ui.label(
                        egui::RichText::new(format!("⚠ Allergies: {allergies}"))
                            .color(ui.visuals().error_fg_color),
                    );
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
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if shared_ui::components::primary_button(ui, "Add walk-in to queue").clicked() {
                    *open_visit = None;
                    self.add_to_queue(patient.id);
                }
            });

            ui.add_space(10.0);
            ui.label(shared_ui::components::semibold("Book appointment"));
            ui.horizontal_wrapped(|ui| {
                label_row(ui, "Date (YYYY-MM-DD)", &mut self.clinic.appt_date);
                label_row(ui, "Time", &mut self.clinic.appt_time);
                label_row(ui, "Reason", &mut self.clinic.appt_reason);
                if shared_ui::components::secondary_button(ui, "Book").clicked() {
                    self.book_appointment(patient.id);
                }
            });

            ui.add_space(10.0);
            ui.label(shared_ui::components::semibold("Visits"));
            if self.clinic.patient_encounters.is_empty() {
                ui.label("No visits yet.");
            } else {
                let encounters = self.clinic.patient_encounters.clone();
                for encounter in &encounters {
                    ui.horizontal(|ui| {
                        ui.label(&encounter.encounter_number);
                        ui.label(&encounter.status);
                        ui.label(encounter.started_at.format("%Y-%m-%d %H:%M").to_string());
                        if shared_ui::components::secondary_compact(ui, "Open visit").clicked() {
                            *open_visit = Some(encounter.id);
                        }
                    });
                }
            }
        });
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

    fn patient_register_form(&mut self, ui: &mut egui::Ui) {
        shared_ui::components::card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Register patient"));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                label_row(ui, "First name", &mut self.clinic.p_first);
                label_row(ui, "Middle name", &mut self.clinic.p_middle);
                label_row(ui, "Last name", &mut self.clinic.p_last);
                label_row(ui, "Sex (F/M)", &mut self.clinic.p_sex);
                label_row(ui, "Date of birth (YYYY-MM-DD)", &mut self.clinic.p_dob);
                label_row(ui, "Phone", &mut self.clinic.p_phone);
                label_row(ui, "Blood group (O+)", &mut self.clinic.p_blood);
            });
            ui.horizontal_wrapped(|ui| {
                label_row(ui, "Allergies", &mut self.clinic.p_allergies);
                label_row(ui, "Chronic conditions", &mut self.clinic.p_chronic);
                label_row(ui, "Address", &mut self.clinic.p_address);
                label_row(ui, "Next of kin", &mut self.clinic.p_next_kin);
                label_row(ui, "Next of kin phone", &mut self.clinic.p_next_phone);
            });
            ui.add_space(8.0);
            if shared_ui::components::primary_button(ui, "Register").clicked() {
                self.register_patient();
            }
        });
    }

    fn register_patient(&mut self) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let c = &self.clinic;
        let input = PatientInput {
            first_name: c.p_first.clone(),
            middle_name: opt(&c.p_middle),
            last_name: c.p_last.clone(),
            sex: c.p_sex.clone(),
            date_of_birth: opt(&c.p_dob),
            phone: opt(&c.p_phone),
            address: opt(&c.p_address),
            next_of_kin: opt(&c.p_next_kin),
            next_of_kin_phone: opt(&c.p_next_phone),
            allergies: opt(&c.p_allergies),
            blood_group: opt(&c.p_blood),
            chronic_conditions: opt(&c.p_chronic),
        };
        let key = Uuid::new_v4().to_string();
        match adapter.create_patient(&self.rt, input, Some(&key)) {
            Ok(patient) => {
                self.status = format!(
                    "Registered {} ({}).",
                    patient.full_name(),
                    patient.patient_number
                );
                self.clinic.p_first.clear();
                self.clinic.p_middle.clear();
                self.clinic.p_last.clear();
                self.clinic.p_dob.clear();
                self.clinic.p_phone.clear();
                self.clinic.p_address.clear();
                self.clinic.p_next_kin.clear();
                self.clinic.p_next_phone.clear();
                self.clinic.p_allergies.clear();
                self.clinic.p_blood.clear();
                self.clinic.p_chronic.clear();
                self.select_patient(patient);
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Registration failed: {message}"),
        }
    }
}
