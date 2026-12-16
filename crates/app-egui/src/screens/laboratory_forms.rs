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
            Self::lab_reason_pills(ui, &mut self.clinic.lab_reason);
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

    /// Indication pills for order-reason fields (toggle segments).
    pub(crate) fn lab_reason_pills(ui: &mut egui::Ui, target: &mut String) {
        use crate::screens::clinical_catalog::{has_phrase, toggle_phrase, LAB_REASON_CHIPS};
        ui.horizontal_wrapped(|ui| {
            for phrase in LAB_REASON_CHIPS {
                let active = has_phrase(target, phrase);
                if chip_toggle(ui, phrase, active) {
                    toggle_phrase(target, phrase);
                }
            }
        });
        ui.add_space(4.0);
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
        let mut clicked: Option<Uuid> = None;
        let mut save = false;
        let mut cancel = false;
        if crate::components::wide_enough(ui, crate::components::PANE_BREAKPOINT) {
            let left_w = crate::components::pane_left_width(ui.available_width(), 520.0);
            egui_extras::StripBuilder::new(ui)
                .size(egui_extras::Size::exact(left_w))
                .size(egui_extras::Size::remainder())
                .cell_layout(egui::Layout::top_down(egui::Align::LEFT))
                .horizontal(|mut strip| {
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                clicked = self.catalogue_list_card(ui, f32::INFINITY);
                            });
                    });
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                egui::ScrollArea::vertical().show(ui, |ui| {
                                    let (s, c) = self.catalogue_form_card(ui);
                                    save = s;
                                    cancel = c;
                                });
                            });
                    });
                });
        } else {
            egui::ScrollArea::vertical().show(ui, |ui| {
                clicked = self.catalogue_list_card(ui, 220.0);
                ui.add_space(12.0);
                let (s, c) = self.catalogue_form_card(ui);
                save = s;
                cancel = c;
            });
        }
        if let Some(id) = clicked {
            self.load_lab_test_for_edit(id);
        }
        if cancel {
            self.cancel_lab_test_edit();
        }
        if save {
            self.save_lab_test();
        }
    }

    /// Catalogue list card; returns the clicked test id (loaded
    /// into the form for editing by the caller).
    fn catalogue_list_card(&mut self, ui: &mut egui::Ui, max_height: f32) -> Option<Uuid> {
        let mut clicked = None;
        section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Test catalogue").size(17.0));
            ui.add_space(4.0);
            shared_ui::components::caption(ui, "Click a test to edit its price, values or ranges.");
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
            let editing_id = self.clinic.lt_editing_id;
            egui::ScrollArea::vertical()
                .max_height(max_height)
                .show(ui, |ui| {
                    for test in tests.iter().filter(|t| lab_test_matches(t, &needle)) {
                        ui.vertical(|ui| {
                            ui.horizontal_wrapped(|ui| {
                                let label = egui::RichText::new(&test.display_name).strong();
                                if ui
                                    .selectable_label(editing_id == Some(test.id), label)
                                    .clicked()
                                {
                                    clicked = Some(test.id);
                                }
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
                        });
                    }
                });
        });
        clicked
    }

    /// Create/edit form card; returns (save clicked, cancel clicked).
    fn catalogue_form_card(&mut self, ui: &mut egui::Ui) -> (bool, bool) {
        let mut save = false;
        let mut cancel = false;
        section_card(ui, |ui| {
            let editing = self.clinic.lt_editing_id.is_some();
            let title = if editing {
                format!("Edit test: {}", self.clinic.lt_editing_label)
            } else {
                "Create your own test".to_string()
            };
            ui.label(shared_ui::components::semibold(title).size(17.0));
            ui.add_space(4.0);
            shared_ui::components::caption(
                ui,
                if editing {
                    "Changes apply to future orders only. The local code and all history are preserved."
                } else {
                    "Only the test name is required. Codes such as LOINC are optional and stay in Advanced."
                },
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
                let editing_self = self.clinic.lt_editing_id.is_some()
                    && self
                        .clinic
                        .lt_name
                        .trim()
                        .eq_ignore_ascii_case(&self.clinic.lt_editing_label);
                let existing = !editing_self
                    && self.clinic.lab_tests.iter().any(|t| {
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
            field(
                ui,
                "Quick comment pills (semicolon separated)",
                &mut self.clinic.lt_quick_comments,
                "Optional phrases offered when entering/reporting this test",
                false,
            );
            ui.add_space(10.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let save_label = if self.clinic.lt_editing_id.is_some() {
                    "Save changes"
                } else {
                    "Save test"
                };
                if shared_ui::components::primary_button(ui, save_label).clicked() {
                    save = true;
                }
                if self.clinic.lt_editing_id.is_some()
                    && shared_ui::components::quiet_compact(ui, "Cancel edit").clicked()
                {
                    cancel = true;
                }
            });
        });
        (save, cancel)
    }
}
