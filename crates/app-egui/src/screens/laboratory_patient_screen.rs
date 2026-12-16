//! Laboratory patient-results view: verified flowsheet rows,
//! plain-words patient explanation toggle, and per-test trend.

use crate::app::NotesApp;
use crate::components::{anomaly_pill, chip_toggle, empty_hint, field, section_card};
use crate::screens::laboratory_screen::{format_result_value, range_text};
use app_core::domain::laboratory::LabResult;
use shared_ui::tokens::TYPE;
use uuid::Uuid;

impl NotesApp {
    pub(crate) fn patient_results_view(&mut self, ui: &mut egui::Ui) {
        let mut load_id: Option<Uuid> = None;
        section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Patient results").size(17.0));
            ui.add_space(6.0);
            field(
                ui,
                "Search patient",
                &mut self.clinic.lab_patient_search,
                "Name or patient number…",
                false,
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
                    let active = self.clinic.lab_results_patient_id == Some(patient.id);
                    let label = format!("{} ({})", patient.full_name(), patient.patient_number);
                    if chip_toggle(ui, &label, active) {
                        load_id = Some(patient.id);
                    }
                }
            });
            ui.checkbox(
                &mut self.clinic.lab_patient_explains,
                "Patient explanation (plain words)",
            );
        });
        if let Some(id) = load_id {
            self.load_lab_patient_results(id);
        }

        ui.add_space(12.0);
        let results = self.clinic.lab_patient_results.clone();
        let tests = self.clinic.lab_tests.clone();
        if self.clinic.lab_results_patient_id.is_some() && results.is_empty() {
            empty_hint(ui, "No verified results for this patient yet.");
            return;
        }
        section_card(ui, |ui| {
            for result in &results {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(&result.display_name_snapshot).strong());
                    ui.label(format_result_value(result));
                    if let Some(unit) = &result.unit_snapshot {
                        ui.label(unit.clone());
                    }
                    if !result.flag_label.is_empty() {
                        let severe = result.flag == "HH" || result.flag == "LL";
                        anomaly_pill(ui, &result.flag_label, severe);
                    }
                    if shared_ui::components::quiet_compact(ui, "Trend").clicked() {
                        self.clinic.lab_trend_test_id = Some(result.component_test_id);
                    }
                });
                let range_caption = range_text(result);
                if !range_caption.is_empty() {
                    shared_ui::components::caption(ui, &range_caption);
                }
                if self.clinic.lab_patient_explains {
                    if let Some(test) = tests.iter().find(|t| t.id == result.component_test_id) {
                        if let Some(explanation) = &test.plain_explanation {
                            if !explanation.is_empty() {
                                ui.label(explanation.clone());
                            }
                        }
                    }
                }
                ui.label(
                    egui::RichText::new(
                        result
                            .verified_at
                            .map(|t| t.format("%Y-%m-%d %H:%M").to_string())
                            .unwrap_or_else(|| {
                                result.created_at.format("%Y-%m-%d %H:%M").to_string()
                            }),
                    )
                    .size(TYPE.small)
                    .color(shared_ui::theme::current(ui.ctx()).text_muted),
                );
                ui.add_space(8.0);
            }
        });

        // Trend for the chosen test: chronological values + deltas.
        if let Some(test_id) = self.clinic.lab_trend_test_id {
            let trend: Vec<&LabResult> = results
                .iter()
                .filter(|r| r.component_test_id == test_id)
                .collect();
            if !trend.is_empty() {
                ui.add_space(12.0);
                section_card(ui, |ui| {
                    ui.label(
                        shared_ui::components::semibold(format!(
                            "Trend — {}",
                            trend[0].display_name_snapshot
                        ))
                        .size(16.0),
                    );
                    ui.add_space(6.0);
                    let mut prev: Option<f64> = None;
                    for result in &trend {
                        let delta = match (prev, result.value_numeric) {
                            (Some(p), Some(v)) => format!("  (Δ {:+.2})", v - p),
                            _ => String::new(),
                        };
                        if result.value_numeric.is_some() {
                            prev = result.value_numeric;
                        }
                        ui.label(format!(
                            "{} — {}{}",
                            result.created_at.format("%Y-%m-%d"),
                            format_result_value(result),
                            delta
                        ));
                    }
                });
            }
        }
    }
}
