use crate::app::NotesApp;
use crate::components::status::status_badge;
use crate::components::{anomaly_pill, chip_toggle, empty_hint, field, section_card};
use crate::screens::clinic_state::LaboratoryTab;
use crate::screens::clinical_catalog::{
    append_line, append_phrase, toggle_phrase, LAB_AMEND_REASON_CHIPS, LAB_COMMENT_CHIPS,
};
use app_core::domain::laboratory::{
    LabOrderView, LabResult, LabTest, FLAG_NORMAL, ORDER_COMPLETED, RESULT_VERIFIED,
};
use shared_ui::tokens::SPACING;
use uuid::Uuid;

/// Deferred action collected while rendering the bench detail;
/// executed by the caller after the UI closure returns.
#[derive(Clone, Copy)]
pub(crate) enum LabAction {
    Sample(Uuid),
    Enter(Uuid),
    Verify(Uuid),
    Amend(Uuid),
    AmendSubmit(Uuid),
}

/// Type-ahead match for the lab catalogue: display name, local
/// code, category, or any synonym ("blood slide", "sugar"...).
pub(crate) fn lab_test_matches(test: &LabTest, needle_lower: &str) -> bool {
    if needle_lower.is_empty() {
        return true;
    }
    test.display_name.to_lowercase().contains(needle_lower)
        || test.local_code.to_lowercase().contains(needle_lower)
        || test.category.to_lowercase().contains(needle_lower)
        || test
            .synonyms
            .as_deref()
            .unwrap_or("")
            .to_lowercase()
            .contains(needle_lower)
}

pub(crate) fn format_result_value(result: &LabResult) -> String {
    if let Some(v) = result.value_numeric {
        v.to_string()
    } else if let Some(code) = &result.value_code {
        code.clone()
    } else {
        result.value_text.clone().unwrap_or_default()
    }
}

pub(crate) fn range_text(result: &LabResult) -> String {
    if let Some(text) = &result.ref_text_snapshot {
        return text.clone();
    }
    match (result.ref_low_snapshot, result.ref_high_snapshot) {
        (Some(lo), Some(hi)) => format!("Normal {lo}–{hi}"),
        (Some(lo), None) => format!("Normal from {lo}"),
        (None, Some(hi)) => format!("Normal up to {hi}"),
        (None, None) => String::new(),
    }
}

impl NotesApp {
    pub fn show_laboratory(&mut self, ui: &mut egui::Ui) {
        if !self.ensure_connected(ui) {
            return;
        }
        self.laboratory_tab_bar(ui);
        ui.add_space(SPACING.sm);
        match self.clinic.laboratory_tab {
            LaboratoryTab::Worklist => self.lab_worklist_view(ui),
            LaboratoryTab::NewOrder => {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    crate::components::page(ui, 860.0, |ui| {
                        self.new_order_form(ui);
                    });
                });
            }
            LaboratoryTab::Catalogue => {
                // Catalogue manages its own panes/scroll (side-by-side
                // list + form on wide windows, stacked when narrow).
                self.catalogue_view(ui);
            }
            LaboratoryTab::PatientResults => {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    crate::components::page(ui, 860.0, |ui| {
                        self.patient_results_view(ui);
                    });
                });
            }
        }
    }

    fn laboratory_tab_bar(&mut self, ui: &mut egui::Ui) {
        let palette = shared_ui::theme::current(ui.ctx());
        let pending = self.clinic.lab_orders.len();
        ui.horizontal_wrapped(|ui| {
            for (tab, label) in [
                (LaboratoryTab::Worklist, format!("Worklist ({pending})")),
                (LaboratoryTab::NewOrder, "New order".to_string()),
                (LaboratoryTab::Catalogue, "Test catalogue".to_string()),
                (LaboratoryTab::PatientResults, "Patient results".to_string()),
            ] {
                let active = self.clinic.laboratory_tab == tab;
                let fill = if active {
                    palette.accent_soft
                } else {
                    palette.surface
                };
                let text_color = if active {
                    palette.accent
                } else {
                    palette.text_muted
                };
                let btn = egui::Button::new(egui::RichText::new(label).color(text_color).strong())
                    .fill(fill)
                    .stroke(egui::Stroke::new(
                        1.0,
                        if active {
                            palette.accent
                        } else {
                            palette.border
                        },
                    ))
                    .corner_radius(egui::CornerRadius::same(shared_ui::tokens::RADII.sm as u8))
                    .min_size(egui::vec2(0.0, 32.0));
                if ui.add(btn).clicked() {
                    self.clinic.laboratory_tab = tab;
                }
            }
        });
    }

    fn lab_worklist_view(&mut self, ui: &mut egui::Ui) {
        let needle = self.clinic.lab_filter.trim().to_lowercase();
        let orders: Vec<LabOrderView> = self
            .clinic
            .lab_orders
            .iter()
            .filter(|view| {
                needle.is_empty()
                    || view.patient_name.to_lowercase().contains(&needle)
                    || view.patient_number.to_lowercase().contains(&needle)
                    || view.order.order_number.to_lowercase().contains(&needle)
                    || view
                        .items
                        .iter()
                        .any(|i| i.display_name_snapshot.to_lowercase().contains(&needle))
            })
            .cloned()
            .collect();
        let selected = self.clinic.selected_lab_order.clone();
        let mut open_id: Option<Uuid> = None;
        let mut action: Option<LabAction> = None;

        if crate::components::wide_enough(ui, crate::components::PANE_BREAKPOINT) {
            let left_w = crate::components::pane_left_width(ui.available_width(), 400.0);
            egui_extras::StripBuilder::new(ui)
                .size(egui_extras::Size::exact(left_w))
                .size(egui_extras::Size::remainder())
                .cell_layout(egui::Layout::top_down(egui::Align::LEFT))
                .horizontal(|mut strip| {
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(SPACING.md as i8))
                            .show(ui, |ui| {
                                open_id = self.lab_order_list(ui, &orders);
                            });
                    });
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(SPACING.md as i8))
                            .show(ui, |ui| {
                                // Detail (samples + one row per test +
                                // verify) is taller than the window for
                                // multi-test orders: it must scroll, like
                                // the narrow layout already does.
                                egui::ScrollArea::vertical().show(ui, |ui| {
                                    if let Some(view) = &selected {
                                        action = self.lab_order_detail(ui, view);
                                    } else {
                                        empty_hint(ui, "Select an order to enter results.");
                                    }
                                });
                            });
                    });
                });
        } else {
            egui::ScrollArea::vertical().show(ui, |ui| {
                crate::components::page(ui, 860.0, |ui| {
                    open_id = self.lab_order_list(ui, &orders);
                    ui.add_space(12.0);
                    if let Some(view) = &selected {
                        let view = view.clone();
                        action = self.lab_order_detail(ui, &view);
                    }
                });
            });
        }

        if let Some(id) = open_id {
            self.open_lab_order(id);
        }
        match action {
            Some(LabAction::Sample(id)) => self.record_lab_sample(id),
            Some(LabAction::Enter(component)) => self.submit_lab_result(component),
            Some(LabAction::Verify(id)) => self.verify_selected_lab_order(id),
            Some(LabAction::Amend(id)) => self.begin_amend(id),
            Some(LabAction::AmendSubmit(id)) => self.submit_lab_amend(id),
            None => {}
        }
    }

    fn lab_order_list(&mut self, ui: &mut egui::Ui, orders: &[LabOrderView]) -> Option<Uuid> {
        ui.label(shared_ui::components::semibold("Pending orders").size(18.0));
        ui.add_space(6.0);
        field(
            ui,
            "Filter",
            &mut self.clinic.lab_filter,
            "Patient, order number or test…",
            false,
        );
        ui.add_space(8.0);
        let mut open_id = None;
        if orders.is_empty() {
            empty_hint(ui, "No pending laboratory orders.");
            return None;
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for view in orders {
                section_card(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(&view.patient_name).strong());
                        ui.label(&view.patient_number);
                        status_badge(ui, &view.order.status);
                    });
                    ui.label(&view.order.order_number);
                    for item in &view.items {
                        ui.label(format!(
                            "{} · {} · {}",
                            item.display_name_snapshot,
                            item.specimen_type_snapshot.as_deref().unwrap_or("—"),
                            item.tube_type_snapshot.as_deref().unwrap_or("—")
                        ));
                    }
                    ui.add_space(6.0);
                    if shared_ui::components::secondary_compact(ui, "Open").clicked() {
                        open_id = Some(view.order.id);
                    }
                });
                ui.add_space(8.0);
            }
        });
        open_id
    }

    fn lab_order_detail(&mut self, ui: &mut egui::Ui, view: &LabOrderView) -> Option<LabAction> {
        let mut action: Option<LabAction> = None;
        section_card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(shared_ui::components::semibold(&view.order.order_number).size(17.0));
                status_badge(ui, &view.order.status);
                if view.order.priority != "ROUTINE" {
                    ui.label(egui::RichText::new(&view.order.priority).strong());
                }
            });
            ui.label(format!(
                "{} · {} · ordered by {} {}",
                view.patient_name,
                view.patient_number,
                view.order.ordered_by.as_deref().unwrap_or("—"),
                view.order.created_at.format("%Y-%m-%d %H:%M")
            ));
            if let Some(reason) = &view.order.reason {
                shared_ui::components::caption(ui, &format!("Reason: {reason}"));
            }
            ui.add_space(8.0);

            // Samples / accessioning.
            ui.label(shared_ui::components::semibold("Samples"));
            if view.samples.is_empty() {
                ui.label("No sample recorded yet.");
            }
            for sample in &view.samples {
                ui.label(format!(
                    "{} — {} · {} · {}",
                    sample.accession_number,
                    sample.specimen_type,
                    sample.tube_type.as_deref().unwrap_or("—"),
                    sample.condition
                ));
            }
            if view.order.status != ORDER_COMPLETED {
                ui.add_space(6.0);
                crate::components::form_grid_2(ui, |cols| {
                    field(
                        &mut cols[0],
                        "Specimen",
                        &mut self.clinic.lab_sample_specimen,
                        "Defaults from the order",
                        false,
                    );
                    crate::components::combo_field(
                        &mut cols[1],
                        "Tube",
                        &mut self.clinic.lab_sample_tube,
                        &app_core::domain::laboratory::TUBE_TYPES,
                        "lab_sample_tube",
                    );
                });
                crate::components::combo_field(
                    ui,
                    "Condition",
                    &mut self.clinic.lab_sample_condition,
                    &app_core::domain::laboratory::SAMPLE_CONDITIONS,
                    "lab_sample_condition",
                );
                if shared_ui::components::secondary_button(ui, "Record sample").clicked() {
                    action = Some(LabAction::Sample(view.order.id));
                }
                ui.add_space(10.0);
            }

            // Result entry, one row per component.
            ui.label(shared_ui::components::semibold("Results"));
            for test in &view.tests {
                let existing = view.results.iter().find(|r| r.component_test_id == test.id);
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(&test.display_name).strong());
                    if let Some(unit) = &test.unit {
                        ui.label(unit.clone());
                    }
                    if let Some(result) = existing {
                        status_badge(ui, &result.status);
                    }
                });
                let range_caption =
                    test.ref_text
                        .clone()
                        .unwrap_or_else(|| match (test.ref_low, test.ref_high) {
                            (Some(lo), Some(hi)) => format!("Normal {lo}–{hi}"),
                            (Some(lo), None) => format!("Normal from {lo}"),
                            (None, Some(hi)) => format!("Normal up to {hi}"),
                            (None, None) => String::new(),
                        });
                if !range_caption.is_empty() {
                    shared_ui::components::caption(ui, &range_caption);
                }
                if let Some(result) = existing {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!(
                            "{} {}",
                            format_result_value(result),
                            result.unit_snapshot.as_deref().unwrap_or("")
                        ));
                        if !result.flag_label.is_empty() {
                            let severe = result.flag == "HH" || result.flag == "LL";
                            anomaly_pill(ui, &result.flag_label, severe);
                        }
                    });
                    if result.status == RESULT_VERIFIED {
                        let verified_at = result
                            .verified_at
                            .map(|t| t.format("%Y-%m-%d %H:%M").to_string())
                            .unwrap_or_default();
                        shared_ui::components::caption(
                            ui,
                            &format!(
                                "Verified {} {}",
                                result.verified_by.as_deref().unwrap_or("—"),
                                verified_at
                            ),
                        );
                        if shared_ui::components::quiet_compact(ui, "Amend result").clicked() {
                            action = Some(LabAction::Amend(result.id));
                        }
                        if self.clinic.lab_amend_result_id == Some(result.id) {
                            field(
                                ui,
                                "Amended value",
                                &mut self.clinic.lab_amend_value,
                                "Corrected result",
                                true,
                            );
                            ui.horizontal_wrapped(|ui| {
                                for phrase in LAB_AMEND_REASON_CHIPS {
                                    let active = self
                                        .clinic
                                        .lab_amend_reason
                                        .split(';')
                                        .any(|s| s.trim().eq_ignore_ascii_case(phrase));
                                    if chip_toggle(ui, phrase, active) {
                                        toggle_phrase(&mut self.clinic.lab_amend_reason, phrase);
                                    }
                                }
                            });
                            field(
                                ui,
                                "Reason for amendment",
                                &mut self.clinic.lab_amend_reason,
                                "Why is this being corrected?",
                                true,
                            );
                            if shared_ui::components::primary_button(ui, "Save amendment").clicked()
                            {
                                action = Some(LabAction::AmendSubmit(result.id));
                            }
                        }
                        continue;
                    }
                }
                if view.order.status == ORDER_COMPLETED {
                    continue;
                }
                // Entry input shaped by the test's value type.
                match test.value_type.as_str() {
                    "CODED" => {
                        let current = self
                            .clinic
                            .lab_result_inputs
                            .get(&test.id)
                            .cloned()
                            .unwrap_or_default();
                        ui.horizontal_wrapped(|ui| {
                            for value in &test.allowed_values {
                                let active = current.eq_ignore_ascii_case(value);
                                if chip_toggle(ui, value, active) {
                                    self.clinic.lab_result_inputs.insert(test.id, value.clone());
                                }
                            }
                        });
                    }
                    _ => {
                        // Per-test quick comments (TEXT results):
                        // this test definition's own pills.
                        if test.value_type == "TEXT" && !test.quick_comments.is_empty() {
                            let current = self
                                .clinic
                                .lab_result_inputs
                                .get(&test.id)
                                .cloned()
                                .unwrap_or_default();
                            ui.horizontal_wrapped(|ui| {
                                for phrase in &test.quick_comments {
                                    let active = current.contains(phrase.as_str());
                                    if chip_toggle(ui, phrase, active) {
                                        let mut next = current.clone();
                                        append_phrase(&mut next, phrase);
                                        self.clinic.lab_result_inputs.insert(test.id, next);
                                    }
                                }
                            });
                        }
                        let hint = if test.value_type == "TEXT" {
                            "Write the result…"
                        } else {
                            "Enter the result…"
                        };
                        let entry = self.clinic.lab_result_inputs.entry(test.id).or_default();
                        let width = ui.available_width();
                        shared_ui::components::text_field(ui, entry, hint, width);
                    }
                }
                if shared_ui::components::secondary_compact(ui, "Save result").clicked() {
                    action = Some(LabAction::Enter(test.id));
                }
            }

            // Verification.
            if view.order.status != ORDER_COMPLETED {
                ui.add_space(12.0);
                let has_critical_preliminary = view
                    .results
                    .iter()
                    .any(|r| r.status != RESULT_VERIFIED && (r.flag == "HH" || r.flag == "LL"));
                if has_critical_preliminary {
                    anomaly_pill(
                        ui,
                        "⚠ Critical result — record who was notified below",
                        true,
                    );
                    ui.add_space(6.0);
                }
                // Quick comments: generic report phrases, this
                // order's flagged tests' own phrases, and
                // context suggestions (critical / rejected sample).
                // Suggestions only insert on click — never auto-added.
                let mut pills: Vec<String> =
                    LAB_COMMENT_CHIPS.iter().map(|s| s.to_string()).collect();
                for test in &view.tests {
                    let flagged = view.results.iter().any(|r| {
                        r.component_test_id == test.id
                            && !r.flag.is_empty()
                            && r.flag != FLAG_NORMAL
                    });
                    if flagged {
                        for phrase in &test.quick_comments {
                            if pills.len() < 12
                                && !pills.iter().any(|p| p.eq_ignore_ascii_case(phrase))
                            {
                                pills.push(phrase.clone());
                            }
                        }
                    }
                }
                if has_critical_preliminary {
                    pills.push("Critical value phoned and read back.".to_string());
                }
                if view
                    .samples
                    .iter()
                    .any(|s| s.condition == "REJECTED" || s.status == "REJECTED")
                {
                    pills.push("Sample rejected — repeat sample requested.".to_string());
                }
                ui.horizontal_wrapped(|ui| {
                    for phrase in &pills {
                        let active = self.clinic.lab_verify_comment.contains(phrase.as_str());
                        if chip_toggle(ui, phrase, active) {
                            append_line(&mut self.clinic.lab_verify_comment, phrase);
                        }
                    }
                });
                ui.add_space(4.0);
                field(
                    ui,
                    "Report comment (optional)",
                    &mut self.clinic.lab_verify_comment,
                    "Shown with the verified report",
                    false,
                );
                field(
                    ui,
                    "Critical result notified to",
                    &mut self.clinic.lab_critical_notified,
                    "Required only if a result is critical",
                    false,
                );
                ui.add_space(8.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if shared_ui::components::primary_button(ui, "Verify & release").clicked() {
                        action = Some(LabAction::Verify(view.order.id));
                    }
                });
            } else if let Some(notified) = &view.order.critical_notified_to {
                shared_ui::components::caption(
                    ui,
                    &format!("Critical result notified to {notified}"),
                );
            }
        });
        action
    }
}
