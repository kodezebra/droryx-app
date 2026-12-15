use crate::app::NotesApp;
use crate::components::date_picker::date_field;
use crate::components::{
    account_field, chip_toggle, combo_field, field, form_column, form_grid_2, section_card,
};
use crate::screens::clinical_catalog::{has_csv_term, toggle_csv_term, ALLERGY_CHIPS};
use app_core::domain::patients::{PatientInput, BLOOD_GROUPS};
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
    pub(crate) fn patient_register_form(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            section_card(ui, |ui| {
                ui.label(shared_ui::components::semibold("Register patient").size(18.0));
                ui.add_space(2.0);
                shared_ui::components::caption(
                    ui,
                    "Only first name, last name and sex are required. Everything else can be completed later.",
                );
                ui.add_space(10.0);
                form_column(ui, 680.0, |ui| {
                form_grid_2(ui, |cols| {
                    field(&mut cols[0], "First name", &mut self.clinic.p_first, "e.g. Jane", true);
                    field(&mut cols[0], "Middle name", &mut self.clinic.p_middle, "Optional", false);
                    date_field(&mut cols[0], "Date of birth", &mut self.clinic.p_dob, &mut self.clinic.dob_picker, false, "dob_picker");
                    field(&mut cols[0], "Phone", &mut self.clinic.p_phone, "07…", false);
                    field(&mut cols[1], "Last name", &mut self.clinic.p_last, "e.g. Doe", true);
                    combo_field(&mut cols[1], "Sex", &mut self.clinic.p_sex, &["F", "M"], "sex");
                    field(&mut cols[1], "Blood group", &mut self.clinic.p_blood, "e.g. O+", false);
                    field(&mut cols[1], "Next of kin phone", &mut self.clinic.p_next_phone, "Optional", false);
                });
                ui.add_space(8.0);
                let blood_bad = {
                    let blood = self.clinic.p_blood.trim().to_uppercase();
                    !blood.is_empty() && !BLOOD_GROUPS.contains(&blood.as_str())
                };
                if blood_bad {
                    shared_ui::components::inline_error(ui, Some("Blood group must be one of A+, A-, B+, B-, AB+, AB-, O+, O-"));
                }
                field(ui, "Allergies", &mut self.clinic.p_allergies, "e.g. Penicillin — rash (optional)", false);
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for chip in ALLERGY_CHIPS {
                        let active = has_csv_term(&self.clinic.p_allergies, chip);
                        if chip_toggle(ui, chip, active) {
                            toggle_csv_term(&mut self.clinic.p_allergies, chip);
                        }
                    }
                });
                ui.add_space(8.0);
                field(ui, "Chronic conditions", &mut self.clinic.p_chronic, "Optional", false);
                ui.add_space(8.0);
                account_field(
                    ui,
                    "Company account (optional)",
                    &mut self.clinic.p_billing_account,
                    &self.clinic.accounts,
                    "patient_account",
                );
                shared_ui::components::caption(
                    ui,
                    "If set, this patient's visits are billed to the company by default.",
                );
                ui.add_space(8.0);
                form_grid_2(ui, |cols| {
                    field(&mut cols[0], "Address", &mut self.clinic.p_address, "Optional", false);
                    field(&mut cols[1], "Next of kin", &mut self.clinic.p_next_kin, "Name (optional)", false);
                });
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if shared_ui::components::primary_button(ui, "Register patient").clicked() {
                        self.register_patient();
                    }
                });
                });
            });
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
            billing_account_id: c.p_billing_account,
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
                self.clinic.p_billing_account = None;
                self.select_patient(patient);
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Registration failed: {message}"),
        }
    }
}
