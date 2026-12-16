//! Pharmacy + billing halves of `ClinicAdapter` (see `adapter.rs`
//! for the transport pattern and the patient/visit methods).

use super::adapter::ClinicAdapter;
use app_core::domain::billing::{
    AssignAccountInput, DiscountInput, DueDateInput, Invoice, InvoiceDetail, Payment, PaymentInput,
};
use app_core::domain::pharmacy::{
    CreatePrescriptionInput, DispenseInput, DispenseResult, Medicine, MedicineInput, MedicineStock,
    Prescription, PrescriptionView, ReceiveStockInput, StockBatch,
};
use tokio::runtime::Runtime;
use uuid::Uuid;

impl ClinicAdapter {
    pub fn list_medicines(&self, rt: &Runtime) -> Result<Vec<MedicineStock>, String> {
        match self {
            Self::Local(s) => s.pharmacy.list_medicines(true).map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json_query("/api/v1/medicines", &[("active", "true")]))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn create_medicine(&self, rt: &Runtime, input: MedicineInput) -> Result<Medicine, String> {
        match self {
            Self::Local(s) => s
                .pharmacy
                .create_medicine(input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json("/api/v1/medicines", &input, None))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn receive_stock(
        &self,
        rt: &Runtime,
        input: ReceiveStockInput,
    ) -> Result<StockBatch, String> {
        match self {
            Self::Local(s) => s
                .pharmacy
                .receive_stock(input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json("/api/v1/stock-batches", &input, None))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn create_prescription(
        &self,
        rt: &Runtime,
        encounter_id: Uuid,
        input: CreatePrescriptionInput,
    ) -> Result<Prescription, String> {
        match self {
            Self::Local(s) => s
                .pharmacy
                .create_prescription(encounter_id, input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/encounters/{encounter_id}/prescriptions"),
                    &input,
                    None,
                ))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn list_pending_prescriptions(
        &self,
        rt: &Runtime,
    ) -> Result<Vec<PrescriptionView>, String> {
        match self {
            Self::Local(s) => s.pharmacy.list_pending().map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json("/api/v1/prescriptions"))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn dispense(
        &self,
        rt: &Runtime,
        prescription_id: Uuid,
        key: &str,
    ) -> Result<DispenseResult, String> {
        let input = DispenseInput::default();
        match self {
            Self::Local(s) => s
                .pharmacy
                .dispense(prescription_id, None, &s.actor, Some(key))
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/prescriptions/{prescription_id}/dispense"),
                    &input,
                    Some(key),
                ))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn ensure_invoice(
        &self,
        rt: &Runtime,
        encounter_id: Uuid,
    ) -> Result<InvoiceDetail, String> {
        match self {
            Self::Local(s) => s
                .billing
                .ensure_invoice(encounter_id, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/encounters/{encounter_id}/invoice"),
                    &(),
                    None,
                ))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn list_invoices(&self, rt: &Runtime) -> Result<Vec<Invoice>, String> {
        match self {
            Self::Local(s) => s.billing.list_invoices(None).map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json("/api/v1/invoices"))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn get_invoice(&self, rt: &Runtime, invoice_id: Uuid) -> Result<InvoiceDetail, String> {
        match self {
            Self::Local(s) => s.billing.get_invoice(invoice_id).map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json(&format!("/api/v1/invoices/{invoice_id}")))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn apply_discount(
        &self,
        rt: &Runtime,
        invoice_id: Uuid,
        input: DiscountInput,
    ) -> Result<InvoiceDetail, String> {
        match self {
            Self::Local(s) => s
                .billing
                .apply_discount(invoice_id, input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/invoices/{invoice_id}/discount"),
                    &input,
                    None,
                ))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn assign_invoice_account(
        &self,
        rt: &Runtime,
        invoice_id: Uuid,
        account_id: Option<Uuid>,
    ) -> Result<InvoiceDetail, String> {
        let input = AssignAccountInput {
            billing_account_id: account_id,
        };
        match self {
            Self::Local(s) => s
                .billing
                .assign_invoice_account(invoice_id, account_id, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/invoices/{invoice_id}/account"),
                    &input,
                    None,
                ))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn set_invoice_due_date(
        &self,
        rt: &Runtime,
        invoice_id: Uuid,
        due_date: Option<String>,
    ) -> Result<InvoiceDetail, String> {
        let input = DueDateInput { due_date };
        match self {
            Self::Local(s) => s
                .billing
                .set_due_date(invoice_id, input.due_date, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/invoices/{invoice_id}/due-date"),
                    &input,
                    None,
                ))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn record_payment(
        &self,
        rt: &Runtime,
        invoice_id: Uuid,
        input: PaymentInput,
        key: &str,
    ) -> Result<Payment, String> {
        match self {
            Self::Local(s) => s
                .billing
                .record_payment(invoice_id, input, &s.actor, Some(key))
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/invoices/{invoice_id}/payments"),
                    &input,
                    Some(key),
                ))
                .map_err(|e| e.to_string()),
        }
    }
}
