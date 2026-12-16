//! Laboratory rendering: worklist order form and the test
//! catalogue (list + create-your-own form). Submission actions
//! live in `laboratory_actions.rs`.

use crate::app::NotesApp;
use crate::components::{chip_toggle, field, form_grid_2, section_card};
use crate::screens::laboratory_screen::lab_test_matches;
use app_core::domain::laboratory::{
    LabTest, PRIORITIES, VALUE_CODED, VALUE_NUMERIC, VALUE_PANEL, VALUE_TEXT,
};
use uuid::Uuid;

pub(crate) fn opt(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

pub(crate) fn split_values(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn toggle_id(ids: &mut Vec<Uuid>, id: Uuid) {
    if let Some(pos) = ids.iter().position(|v| *v == id) {
        ids.remove(pos);
    } else {
        ids.push(id);
    }
}

impl NotesApp {
    pub(crate) fn refresh_selected_lab_order(&mut self) {
        let (Some(adapter), Some(view)) =
            (self.adapter.clone(), self.clinic.selected_lab_order.clone())
        else {
            return;
        };
        match adapter.get_lab_order(&self.rt, view.order.id) {
            Ok(fresh) => self.clinic.selected_lab_order = Some(fresh),
            Err(message) => self.status = format!("Could not reload lab order: {message}"),
        }
    }

    pub(crate) fn open_lab_order(&mut self, id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        match adapter.get_lab_order(&self.rt, id) {
            Ok(view) => {
                self.clinic.lab_result_inputs.clear();
                self.clinic.lab_amend_result_id = None;
                self.clinic.lab_verify_comment.clear();
                self.clinic.lab_critical_notified.clear();
                self.clinic.selected_lab_order = Some(view);
            }
            Err(message) => self.status = format!("Could not open lab order: {message}"),
        }
    }

    // ---- New order (Laboratory workspace) --------------------------------

    pub(crate) fn new_order_form(&mut self, ui: &mut egui::Ui) {
        let mut create = false;
        section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("New laboratory order").size(17.0));
            ui.add_space(6.0);
            field(
                ui,
                "Patient",
                &mut self.clinic.lab_patient_search,
                "Search name or patient number…",
                true,
            );
            let needle = self.clinic.lab_patient_search.trim().to_lowercase();
            let patients = self.clinic.patients.clone();
            ui.horizontal_wrapped(|ui| {
                for patient in patients
                    .iter()
                    .filter(|p| {
                        needle.is_empty()
                            || p.full_name().to_lowercase().contains(&needle)
                            || p.patient_number.to_lowercase().contains(&needle)
                    })
                    .take(6)
                {
                    let active = self.clinic.lab_patient_id == Some(patient.id);
                    let label = format!("{} ({})", patient.full_name(), patient.patient_number);
                    if chip_toggle(ui, &label, active) {
                        self.clinic.lab_patient_id = Some(patient.id);
                    }
                }
            });
            ui.add_space(8.0);
            let picker_tests = self.clinic.lab_tests.clone();
            Self::lab_test_picker(
                ui,
                &picker_tests,
                &mut self.clinic.lab_search,
                &mut self.clinic.lab_test_ids,
            );
            ui.add_space(8.0);
            Self::lab_priority_picker(ui, &mut self.clinic.lab_priority);
            field(
                ui,
                "Reason (optional)",
                &mut self.clinic.lab_reason,
                "e.g. Fever, ?malaria + anaemia",
                false,
            );
            let tests = self.clinic.lab_tests.clone();
            let selected_total: i64 = self
                .clinic
                .lab_test_ids
                .iter()
                .filter_map(|id| tests.iter().find(|t| t.id == *id))
                .map(|t| t.price_ugx)
                .sum();
            shared_ui::components::caption(
                ui,
                &format!(
                    "{} test(s) selected · catalogue total {selected_total} UGX (panel prices may come from components)",
                    self.clinic.lab_test_ids.len()
                ),
            );
            ui.add_space(10.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if shared_ui::components::primary_button(ui, "Send order to Laboratory").clicked() {
                    create = true;
                }
            });
        });
        if create {
            self.create_lab_order_here();
        }
    }

    /// Shared test type-ahead + selected list used by the lab
    /// workspace order form and the consultation section.
    /// Associated function (not a method) so callers can pass
    /// disjoint `ClinicUi` fields without borrowing all of `self`.
    pub(crate) fn lab_test_picker(
        ui: &mut egui::Ui,
        tests: &[LabTest],
        search: &mut String,
        selected: &mut Vec<Uuid>,
    ) {
        field(
            ui,
            "Search tests",
            search,
            "Name, nickname or category…",
            true,
        );
        let needle = search.trim().to_lowercase();
        ui.horizontal_wrapped(|ui| {
            for test in tests
                .iter()
                .filter(|t| lab_test_matches(t, &needle))
                .take(10)
            {
                let active = selected.contains(&test.id);
                let label = if test.is_panel {
                    format!("{} (panel)", test.display_name)
                } else {
                    test.display_name.clone()
                };
                if chip_toggle(ui, &label, active) {
                    toggle_id(selected, test.id);
                }
            }
        });
        let mut remove: Option<Uuid> = None;
        for id in selected.iter() {
            let name = tests
                .iter()
                .find(|t| t.id == *id)
                .map(|t| t.display_name.clone())
                .unwrap_or_else(|| "Test".to_string());
            ui.horizontal(|ui| {
                ui.label(name);
                if shared_ui::components::quiet_compact(ui, "Remove").clicked() {
                    remove = Some(*id);
                }
            });
        }
        if let Some(id) = remove {
            toggle_id(selected, id);
        }
    }

    pub(crate) fn lab_priority_picker(ui: &mut egui::Ui, priority: &mut String) {
        ui.horizontal_wrapped(|ui| {
            for p in PRIORITIES {
                let active = priority.eq_ignore_ascii_case(p);
                let label = match p {
                    "STAT" => "STAT (urgent now)",
                    _ => p,
                };
                if chip_toggle(ui, label, active) {
                    *priority = p.to_string();
                }
            }
        });
        ui.add_space(6.0);
    }

    // ---- Catalogue ---------------------------------------------------------

    pub(crate) fn catalogue_view(&mut self, ui: &mut egui::Ui) {
        let mut save = false;
        section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Test catalogue").size(17.0));
            ui.add_space(6.0);
            field(
                ui,
                "Filter",
                &mut self.clinic.lt_filter,
                "Name, nickname, category or code…",
                false,
            );
            let needle = self.clinic.lt_filter.trim().to_lowercase();
            let tests = self.clinic.lab_tests.clone();
            egui::ScrollArea::vertical()
                .max_height(220.0)
                .show(ui, |ui| {
                    for test in tests.iter().filter(|t| lab_test_matches(t, &needle)) {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new(&test.display_name).strong());
                            shared_ui::components::caption(
                                ui,
                                &format!(
                                    "{} · {} · {}{} · {} UGX{}",
                                    test.category,
                                    test.specimen_type,
                                    test.tube_type.as_deref().unwrap_or("—"),
                                    test.unit
                                        .as_ref()
                                        .map(|u| format!(" · {u}"))
                                        .unwrap_or_default(),
                                    test.price_ugx,
                                    if test.is_seeded { " · seeded" } else { "" }
                                ),
                            );
                        });
                    }
                });
        });
        ui.add_space(12.0);
        section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Create your own test").size(17.0));
            ui.add_space(4.0);
            shared_ui::components::caption(
                ui,
                "Only the test name is required. Codes such as LOINC are optional and stay in Advanced.",
            );
            ui.add_space(8.0);
            field(
                ui,
                "Test name",
                &mut self.clinic.lt_name,
                "What staff and patients call it",
                true,
            );
            if !self.clinic.lt_name.trim().is_empty() {
                let existing = self.clinic.lab_tests.iter().any(|t| {
                    t.display_name
                        .eq_ignore_ascii_case(self.clinic.lt_name.trim())
                });
                if existing {
                    crate::components::anomaly_pill(
                        ui,
                        "A test with this name already exists — consider using it instead",
                        false,
                    );
                    ui.add_space(6.0);
                }
            }
            field(
                ui,
                "Also known as (nicknames, comma separated)",
                &mut self.clinic.lt_synonyms,
                "e.g. blood slide, malaria test",
                false,
            );
            form_grid_2(ui, |cols| {
                field(
                    &mut cols[0],
                    "Category",
                    &mut self.clinic.lt_category,
                    "e.g. Hematology",
                    false,
                );
                field(
                    &mut cols[0],
                    "Specimen",
                    &mut self.clinic.lt_specimen,
                    "Blood, Urine, Stool, Serum…",
                    false,
                );
                crate::components::combo_field(
                    &mut cols[1],
                    "Tube",
                    &mut self.clinic.lt_tube,
                    &app_core::domain::laboratory::TUBE_TYPES,
                    "lt_tube",
                );
                field(
                    &mut cols[1],
                    "Price (UGX)",
                    &mut self.clinic.lt_price,
                    "Optional",
                    false,
                );
            });
            ui.add_space(6.0);
            shared_ui::components::field_label(ui, "Result is entered as");
            ui.horizontal_wrapped(|ui| {
                for (value, label) in [
                    (VALUE_NUMERIC, "A number"),
                    (VALUE_CODED, "A choice"),
                    (VALUE_TEXT, "Written report"),
                    (VALUE_PANEL, "Panel (group of tests)"),
                ] {
                    let active = self.clinic.lt_type.eq_ignore_ascii_case(value);
                    if chip_toggle(ui, label, active) {
                        self.clinic.lt_type = value.to_string();
                    }
                }
            });
            ui.add_space(6.0);
            let result_type = self.clinic.lt_type.clone();
            if result_type.eq_ignore_ascii_case(VALUE_NUMERIC) {
                form_grid_2(ui, |cols| {
                    field(
                        &mut cols[0],
                        "Unit",
                        &mut self.clinic.lt_unit,
                        "e.g. g/dL, mmol/L",
                        false,
                    );
                    field(
                        &mut cols[0],
                        "Normal range text",
                        &mut self.clinic.lt_ref_text,
                        "Optional display text",
                        false,
                    );
                    field(
                        &mut cols[1],
                        "Normal from",
                        &mut self.clinic.lt_ref_low,
                        "Optional number",
                        false,
                    );
                    field(
                        &mut cols[1],
                        "Normal to",
                        &mut self.clinic.lt_ref_high,
                        "Optional number",
                        false,
                    );
                });
            } else if result_type.eq_ignore_ascii_case(VALUE_CODED) {
                field(
                    ui,
                    "Allowed values (comma separated)",
                    &mut self.clinic.lt_allowed,
                    "Negative, Positive, 1+, 2+",
                    true,
                );
                field(
                    ui,
                    "Normal values (comma separated)",
                    &mut self.clinic.lt_normal,
                    "Values counted as normal",
                    false,
                );
            } else if result_type.eq_ignore_ascii_case(VALUE_PANEL) {
                shared_ui::components::caption(ui, "Components in this panel (tap to add/remove):");
                let tests = self.clinic.lab_tests.clone();
                egui::ScrollArea::vertical()
                    .max_height(150.0)
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for test in tests.iter().filter(|t| !t.is_panel) {
                                let active = self.clinic.lt_panel_ids.contains(&test.id);
                                if chip_toggle(ui, &test.display_name, active) {
                                    toggle_id(&mut self.clinic.lt_panel_ids, test.id);
                                }
                            }
                        });
                    });
            }
            ui.add_space(6.0);
            egui::CollapsingHeader::new("Advanced (optional)")
                .show(ui, |ui| {
                    field(
                        ui,
                        "Standard code (LOINC)",
                        &mut self.clinic.lt_loinc,
                        "Leave blank unless you know it",
                        false,
                    );
                    shared_ui::components::caption(
                        ui,
                        "Critical (danger) limits are honoured when set on seeded tests; custom-test critical limits are not edited here yet.",
                    );
                });
            field(
                ui,
                "In plain words, this test checks",
                &mut self.clinic.lt_explanation,
                "Shown to patients, e.g. checks the sugar level in your blood",
                false,
            );
            ui.add_space(10.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if shared_ui::components::primary_button(ui, "Save test").clicked() {
                    save = true;
                }
            });
        });
        if save {
            self.create_lab_test();
        }
    }
}
