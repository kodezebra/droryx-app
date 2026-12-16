//! Laboratory actions: sample recording, result entry,
//! verification, amendment, catalogue/order creation submits.
//! Rendering lives in `laboratory_forms.rs` and
//! `laboratory_screen.rs`.

use crate::app::NotesApp;
use crate::screens::clinic_state::{parse_opt_f64, parse_opt_i64};
use crate::screens::laboratory_forms::{opt, split_values};
use app_core::domain::laboratory::{
    AmendResultInput, CreateLabOrderInput, LabTest, LabTestInput, ResultInput, SampleInput,
    VerifyLabOrderInput, VALUE_CODED, VALUE_NUMERIC, VALUE_PANEL,
};
use uuid::Uuid;

impl NotesApp {
    pub(crate) fn record_lab_sample(&mut self, order_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let input = SampleInput {
            specimen_type: opt(&self.clinic.lab_sample_specimen.clone()),
            tube_type: opt(&self.clinic.lab_sample_tube.clone()),
            collected_at: None,
            received_at: None,
            condition: opt(&self.clinic.lab_sample_condition.clone()),
        };
        match adapter.record_lab_sample(&self.rt, order_id, input) {
            Ok(sample) => {
                self.clinic.lab_sample_specimen.clear();
                self.clinic.lab_sample_tube.clear();
                self.status = format!("Sample {} recorded.", sample.accession_number);
                self.needs_refresh = true;
                self.refresh_selected_lab_order();
            }
            Err(message) => self.status = format!("Record sample failed: {message}"),
        }
    }

    fn build_result_input(
        &mut self,
        test: &LabTest,
        raw: &str,
        sample_id: Option<Uuid>,
    ) -> Option<ResultInput> {
        let mut input = ResultInput {
            component_test_id: test.id,
            sample_id,
            ..Default::default()
        };
        match test.value_type.as_str() {
            VALUE_NUMERIC => match raw.trim().parse::<f64>() {
                Ok(v) => input.value_numeric = Some(v),
                Err(_) => {
                    self.status = format!("{} must be a number.", test.display_name);
                    return None;
                }
            },
            VALUE_CODED => input.value_code = Some(raw.trim().to_string()),
            _ => input.value_text = Some(raw.trim().to_string()),
        }
        Some(input)
    }

    pub(crate) fn submit_lab_result(&mut self, component_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let Some(view) = self.clinic.selected_lab_order.clone() else {
            return;
        };
        let Some(test) = view.tests.iter().find(|t| t.id == component_id).cloned() else {
            self.status = "That test is not on the selected order.".into();
            return;
        };
        let raw = self
            .clinic
            .lab_result_inputs
            .get(&component_id)
            .cloned()
            .unwrap_or_default();
        let sample_id = view
            .samples
            .iter()
            .rev()
            .find(|s| s.condition == "ACCEPTABLE")
            .map(|s| s.id);
        let Some(input) = self.build_result_input(&test, &raw, sample_id) else {
            return;
        };
        match adapter.enter_lab_result(&self.rt, view.order.id, input) {
            Ok(_) => {
                self.status = format!("{} saved (preliminary).", test.display_name);
                self.refresh_selected_lab_order();
            }
            Err(message) => self.status = format!("Save result failed: {message}"),
        }
    }

    pub(crate) fn verify_selected_lab_order(&mut self, order_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let input = VerifyLabOrderInput {
            comment: opt(&self.clinic.lab_verify_comment.clone()),
            critical_notified_to: opt(&self.clinic.lab_critical_notified.clone()),
        };
        let key = Uuid::new_v4().to_string();
        match adapter.verify_lab_order(&self.rt, order_id, input, &key) {
            Ok(view) => {
                self.clinic.selected_lab_order = Some(view);
                self.clinic.lab_verify_comment.clear();
                self.clinic.lab_critical_notified.clear();
                self.clinic.lab_result_inputs.clear();
                self.status = "Laboratory results verified and released.".into();
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Verify failed: {message}"),
        }
    }

    pub(crate) fn begin_amend(&mut self, result_id: Uuid) {
        self.clinic.lab_amend_result_id = Some(result_id);
        self.clinic.lab_amend_value.clear();
        self.clinic.lab_amend_reason.clear();
    }

    pub(crate) fn submit_lab_amend(&mut self, result_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let Some(view) = self.clinic.selected_lab_order.clone() else {
            return;
        };
        let Some(old) = view.results.iter().find(|r| r.id == result_id).cloned() else {
            self.status = "Result no longer on this order.".into();
            return;
        };
        let Some(test) = view
            .tests
            .iter()
            .find(|t| t.id == old.component_test_id)
            .cloned()
        else {
            self.status = "Test definition not found for amendment.".into();
            return;
        };
        let raw = self.clinic.lab_amend_value.clone();
        let mut input = AmendResultInput {
            reason: self.clinic.lab_amend_reason.clone(),
            sample_id: old.sample_id,
            ..Default::default()
        };
        match test.value_type.as_str() {
            VALUE_NUMERIC => match raw.trim().parse::<f64>() {
                Ok(v) => input.value_numeric = Some(v),
                Err(_) => {
                    self.status = format!("{} must be a number.", test.display_name);
                    return;
                }
            },
            VALUE_CODED => input.value_code = Some(raw.trim().to_string()),
            _ => input.value_text = Some(raw.trim().to_string()),
        }
        match adapter.amend_lab_result(&self.rt, result_id, input) {
            Ok(_) => {
                self.clinic.lab_amend_result_id = None;
                self.clinic.lab_amend_value.clear();
                self.clinic.lab_amend_reason.clear();
                self.status = "Result amended. The original is kept as superseded.".into();
                self.needs_refresh = true;
                self.refresh_selected_lab_order();
            }
            Err(message) => self.status = format!("Amendment failed: {message}"),
        }
    }

    pub(crate) fn load_lab_patient_results(&mut self, patient_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        self.clinic.lab_results_patient_id = Some(patient_id);
        self.clinic.lab_trend_test_id = None;
        match adapter.patient_lab_results(&self.rt, patient_id) {
            Ok(results) => self.clinic.lab_patient_results = results,
            Err(message) => self.status = format!("Could not load patient results: {message}"),
        }
    }

    pub(crate) fn create_lab_order_here(&mut self) {
        let (Some(adapter), Some(patient_id)) = (self.adapter.clone(), self.clinic.lab_patient_id)
        else {
            self.status = "Choose a patient first.".into();
            return;
        };
        if self.clinic.lab_test_ids.is_empty() {
            self.status = "Choose at least one test.".into();
            return;
        }
        let input = CreateLabOrderInput {
            patient_id,
            encounter_id: None,
            test_ids: self.clinic.lab_test_ids.clone(),
            priority: opt(&self.clinic.lab_priority.clone()),
            reason: opt(&self.clinic.lab_reason.clone()),
        };
        let key = Uuid::new_v4().to_string();
        match adapter.create_lab_order(&self.rt, input, Some(&key)) {
            Ok(order) => {
                self.clinic.lab_test_ids.clear();
                self.clinic.lab_reason.clear();
                self.status = format!("Laboratory order {} created.", order.order_number);
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Create lab order failed: {message}"),
        }
    }

    fn clear_lab_test_form(&mut self) {
        self.clinic.lt_editing_id = None;
        self.clinic.lt_editing_label.clear();
        self.clinic.lt_name.clear();
        self.clinic.lt_synonyms.clear();
        self.clinic.lt_category.clear();
        self.clinic.lt_specimen = "Blood".to_string();
        self.clinic.lt_tube.clear();
        self.clinic.lt_type = VALUE_NUMERIC.to_string();
        self.clinic.lt_unit.clear();
        self.clinic.lt_ref_low.clear();
        self.clinic.lt_ref_high.clear();
        self.clinic.lt_ref_text.clear();
        self.clinic.lt_price.clear();
        self.clinic.lt_loinc.clear();
        self.clinic.lt_explanation.clear();
        self.clinic.lt_quick_comments.clear();
        self.clinic.lt_allowed.clear();
        self.clinic.lt_normal.clear();
        self.clinic.lt_panel_ids.clear();
    }

    pub(crate) fn cancel_lab_test_edit(&mut self) {
        self.clear_lab_test_form();
        self.status = "Edit cancelled — back to creating a new test.".into();
    }

    /// Clicking a catalogue row loads that test into the form for
    /// editing (price, ranges, values, panel components...).
    pub(crate) fn load_lab_test_for_edit(&mut self, id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        match adapter.get_lab_test(&self.rt, id) {
            Ok(detail) => {
                let test = &detail.test;
                self.clinic.lt_editing_id = Some(test.id);
                self.clinic.lt_editing_label = test.display_name.clone();
                self.clinic.lt_name = test.display_name.clone();
                self.clinic.lt_synonyms = test.synonyms.clone().unwrap_or_default();
                self.clinic.lt_category = test.category.clone();
                self.clinic.lt_specimen = test.specimen_type.clone();
                self.clinic.lt_tube = test.tube_type.clone().unwrap_or_default();
                self.clinic.lt_type = test.value_type.clone();
                self.clinic.lt_unit = test.unit.clone().unwrap_or_default();
                self.clinic.lt_ref_low = test.ref_low.map(|v| v.to_string()).unwrap_or_default();
                self.clinic.lt_ref_high = test.ref_high.map(|v| v.to_string()).unwrap_or_default();
                self.clinic.lt_ref_text = test.ref_text.clone().unwrap_or_default();
                self.clinic.lt_price = test.price_ugx.to_string();
                self.clinic.lt_loinc = test.loinc_code.clone().unwrap_or_default();
                self.clinic.lt_explanation = test.plain_explanation.clone().unwrap_or_default();
                self.clinic.lt_quick_comments = test.quick_comments.join("; ");
                self.clinic.lt_allowed = test.allowed_values.join(", ");
                self.clinic.lt_normal = test.normal_values.join(", ");
                self.clinic.lt_panel_ids = detail.components.iter().map(|c| c.id).collect();
                self.status = format!(
                    "Editing '{}' ({}) — change price/ranges/values, then Save changes.",
                    test.display_name, test.local_code
                );
            }
            Err(message) => self.status = format!("Could not load test for editing: {message}"),
        }
    }

    /// Save the catalogue form: updates the editing test when one
    /// is loaded, otherwise creates a new test.
    pub(crate) fn save_lab_test(&mut self) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let editing_id = self.clinic.lt_editing_id;
        let is_coded = self.clinic.lt_type.eq_ignore_ascii_case(VALUE_CODED);
        let is_panel = self.clinic.lt_type.eq_ignore_ascii_case(VALUE_PANEL);
        let input = LabTestInput {
            display_name: self.clinic.lt_name.clone(),
            synonyms: opt(&self.clinic.lt_synonyms.clone()),
            category: opt(&self.clinic.lt_category.clone()),
            specimen_type: opt(&self.clinic.lt_specimen.clone()),
            tube_type: opt(&self.clinic.lt_tube.clone()),
            loinc_code: opt(&self.clinic.lt_loinc.clone()),
            value_type: Some(self.clinic.lt_type.clone()),
            unit: opt(&self.clinic.lt_unit.clone()),
            ref_low: parse_opt_f64(&self.clinic.lt_ref_low.clone()),
            ref_high: parse_opt_f64(&self.clinic.lt_ref_high.clone()),
            ref_text: opt(&self.clinic.lt_ref_text.clone()),
            critical_low: None,
            critical_high: None,
            allowed_values: if is_coded {
                split_values(&self.clinic.lt_allowed.clone())
            } else {
                Vec::new()
            },
            normal_values: if is_coded {
                split_values(&self.clinic.lt_normal.clone())
            } else {
                Vec::new()
            },
            plain_explanation: opt(&self.clinic.lt_explanation.clone()),
            quick_comments: self
                .clinic
                .lt_quick_comments
                .split(';')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect(),
            price_ugx: parse_opt_i64(&self.clinic.lt_price.clone()).unwrap_or(0),
            component_ids: if is_panel {
                self.clinic.lt_panel_ids.clone()
            } else {
                Vec::new()
            },
        };
        let result = match editing_id {
            Some(id) => adapter.update_lab_test(&self.rt, id, input),
            None => adapter.create_lab_test(&self.rt, input),
        };
        match result {
            Ok(detail) => {
                self.clear_lab_test_form();
                self.status = format!(
                    "Test '{}' saved ({}). New price/values apply to future orders.",
                    detail.test.display_name, detail.test.local_code
                );
                self.needs_refresh = true;
            }
            Err(message) => {
                self.status = format!(
                    "{} failed: {message}",
                    if editing_id.is_some() {
                        "Save changes"
                    } else {
                        "Create test"
                    }
                )
            }
        }
    }
}
