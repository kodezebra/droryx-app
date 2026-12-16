//! Laboratory half of `ClinicAdapter` (see `adapter.rs` for the
//! transport pattern and `adapter_pharmacy.rs` for the exemplar).

use super::adapter::ClinicAdapter;
use app_core::domain::laboratory::{
    AmendResultInput, CreateLabOrderInput, LabOrder, LabOrderView, LabResult, LabSample, LabTest,
    LabTestDetail, LabTestInput, ResultInput, SampleInput, VerifyLabOrderInput,
};
use tokio::runtime::Runtime;
use uuid::Uuid;

impl ClinicAdapter {
    pub fn list_lab_tests(&self, rt: &Runtime) -> Result<Vec<LabTest>, String> {
        match self {
            Self::Local(s) => s
                .laboratory
                .list_tests(true, None, None)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json_query("/api/v1/lab-tests", &[("active", "true")]))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn get_lab_test(&self, rt: &Runtime, id: Uuid) -> Result<LabTestDetail, String> {
        match self {
            Self::Local(s) => s.laboratory.get_test(id).map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json(&format!("/api/v1/lab-tests/{id}")))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn update_lab_test(
        &self,
        rt: &Runtime,
        id: Uuid,
        input: LabTestInput,
    ) -> Result<LabTestDetail, String> {
        match self {
            Self::Local(s) => s
                .laboratory
                .update_test(id, input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.put_json(&format!("/api/v1/lab-tests/{id}"), &input))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn create_lab_test(
        &self,
        rt: &Runtime,
        input: LabTestInput,
    ) -> Result<LabTestDetail, String> {
        match self {
            Self::Local(s) => s
                .laboratory
                .create_test(input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json("/api/v1/lab-tests", &input, None))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn create_lab_order(
        &self,
        rt: &Runtime,
        input: CreateLabOrderInput,
        key: Option<&str>,
    ) -> Result<LabOrder, String> {
        match self {
            Self::Local(s) => s
                .laboratory
                .create_order(input, &s.actor, key)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json("/api/v1/lab-orders", &input, key))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn list_lab_orders(
        &self,
        rt: &Runtime,
        status: Option<&str>,
    ) -> Result<Vec<LabOrderView>, String> {
        match self {
            Self::Local(s) => s
                .laboratory
                .list_orders(status, None)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => {
                let result = match status {
                    Some(s) => {
                        rt.block_on(c.get_json_query("/api/v1/lab-orders", &[("status", s)]))
                    }
                    None => rt.block_on(c.get_json("/api/v1/lab-orders")),
                };
                result.map_err(|e| e.to_string())
            }
        }
    }

    pub fn get_lab_order(&self, rt: &Runtime, id: Uuid) -> Result<LabOrderView, String> {
        match self {
            Self::Local(s) => s.laboratory.get_view(id).map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json(&format!("/api/v1/lab-orders/{id}")))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn record_lab_sample(
        &self,
        rt: &Runtime,
        order_id: Uuid,
        input: SampleInput,
    ) -> Result<LabSample, String> {
        match self {
            Self::Local(s) => s
                .laboratory
                .record_sample(order_id, input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/lab-orders/{order_id}/samples"),
                    &input,
                    None,
                ))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn enter_lab_result(
        &self,
        rt: &Runtime,
        order_id: Uuid,
        input: ResultInput,
    ) -> Result<LabResult, String> {
        match self {
            Self::Local(s) => s
                .laboratory
                .enter_result(order_id, input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/lab-orders/{order_id}/results"),
                    &input,
                    None,
                ))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn verify_lab_order(
        &self,
        rt: &Runtime,
        order_id: Uuid,
        input: VerifyLabOrderInput,
        key: &str,
    ) -> Result<LabOrderView, String> {
        match self {
            Self::Local(s) => s
                .laboratory
                .verify_order(order_id, input, &s.actor, Some(key))
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/lab-orders/{order_id}/verify"),
                    &input,
                    Some(key),
                ))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn amend_lab_result(
        &self,
        rt: &Runtime,
        result_id: Uuid,
        input: AmendResultInput,
    ) -> Result<LabResult, String> {
        match self {
            Self::Local(s) => s
                .laboratory
                .amend_result(result_id, input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/lab-results/{result_id}/amend"),
                    &input,
                    None,
                ))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn patient_lab_results(
        &self,
        rt: &Runtime,
        patient_id: Uuid,
    ) -> Result<Vec<LabResult>, String> {
        match self {
            Self::Local(s) => s
                .laboratory
                .patient_results(patient_id, true)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json(&format!("/api/v1/patients/{patient_id}/lab-results")))
                .map_err(|e| e.to_string()),
        }
    }
}
