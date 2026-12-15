//! Billing actions for the open invoice: opening/syncing the
//! invoice form fields, discount, company assignment, due date,
//! and recording desk payments. See `billing_screen.rs` for the
//! table + detail rendering.

use crate::app::NotesApp;
use app_core::domain::billing::{DiscountInput, PaymentInput};
use uuid::Uuid;

impl NotesApp {
    pub(crate) fn open_encounter_invoice(&mut self, encounter_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let prev_id = self.clinic.selected_invoice.as_ref().map(|d| d.invoice.id);
        match adapter.ensure_invoice(&self.rt, encounter_id) {
            Ok(detail) => {
                self.status = format!("Invoice {} opened.", detail.invoice.invoice_number);
                let changed = prev_id != Some(detail.invoice.id);
                self.clinic.selected_invoice = Some(detail.clone());
                if changed {
                    self.clear_payment_form();
                }
                self.sync_invoice_fields(&detail);
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Open invoice failed: {message}"),
        }
    }

    pub(crate) fn open_invoice(&mut self, invoice_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let prev_id = self.clinic.selected_invoice.as_ref().map(|d| d.invoice.id);
        match adapter.get_invoice(&self.rt, invoice_id) {
            Ok(detail) => {
                let changed = prev_id != Some(detail.invoice.id);
                self.clinic.selected_invoice = Some(detail.clone());
                if changed {
                    self.clear_payment_form();
                }
                self.sync_invoice_fields(&detail);
            }
            Err(message) => self.status = format!("Load invoice failed: {message}"),
        }
    }

    fn clear_payment_form(&mut self) {
        self.clinic.pay_amount.clear();
        self.clinic.pay_reference.clear();
        self.clinic.pay_idempotency_key = None;
        self.clinic.pay_key_amount.clear();
    }

    /// Keep the discount/due-date/company fields showing the open
    /// invoice's current values (never another invoice's leftovers).
    fn sync_invoice_fields(&mut self, detail: &app_core::domain::billing::InvoiceDetail) {
        self.clinic.pay_discount = detail.invoice.discount.to_string();
        self.clinic.pay_discount_reason =
            detail.invoice.discount_reason.clone().unwrap_or_default();
        self.clinic.pay_due_date = detail.invoice.due_date.clone().unwrap_or_default();
        self.clinic.pay_bill_account = detail.invoice.billing_account_id;
    }

    pub(crate) fn apply_discount(&mut self, invoice_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let Ok(amount) = self.clinic.pay_discount.trim().parse::<i64>() else {
            self.status = "Discount must be a whole number of shillings.".into();
            return;
        };
        let reason_text = self.clinic.pay_discount_reason.trim();
        let input = DiscountInput {
            amount,
            reason: if reason_text.is_empty() {
                None
            } else {
                Some(reason_text.to_string())
            },
        };
        match adapter.apply_discount(&self.rt, invoice_id, input) {
            Ok(detail) => {
                self.status = format!("Discount saved — total {} UGX.", detail.invoice.total);
                self.clinic.selected_invoice = Some(detail.clone());
                self.sync_invoice_fields(&detail);
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Discount failed: {message}"),
        }
    }

    pub(crate) fn assign_invoice_account(&mut self, invoice_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let account_id = self.clinic.pay_bill_account;
        match adapter.assign_invoice_account(&self.rt, invoice_id, account_id) {
            Ok(detail) => {
                self.status = match detail.invoice.billing_account_id {
                    Some(_) => "Invoice billed to the company account.".into(),
                    None => "Invoice billed to the patient.".into(),
                };
                self.clinic.selected_invoice = Some(detail.clone());
                self.sync_invoice_fields(&detail);
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Set company failed: {message}"),
        }
    }

    pub(crate) fn set_invoice_due_date(&mut self, invoice_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let text = self.clinic.pay_due_date.trim().to_string();
        let due = if text.is_empty() { None } else { Some(text) };
        match adapter.set_invoice_due_date(&self.rt, invoice_id, due) {
            Ok(detail) => {
                self.status = "Due date saved.".into();
                self.clinic.selected_invoice = Some(detail.clone());
                self.sync_invoice_fields(&detail);
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Due date failed: {message}"),
        }
    }

    pub(crate) fn record_payment(&mut self, invoice_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let Ok(amount) = self.clinic.pay_amount.trim().parse::<i64>() else {
            self.status = "Amount must be a whole number of shillings.".into();
            return;
        };
        // One idempotency key per amount entered: retries of the same
        // click cannot double-pay; changing the amount gets a new key.
        if self.clinic.pay_key_amount != self.clinic.pay_amount
            || self.clinic.pay_idempotency_key.is_none()
        {
            self.clinic.pay_idempotency_key = Some(Uuid::new_v4().to_string());
            self.clinic.pay_key_amount = self.clinic.pay_amount.clone();
        }
        let key = self.clinic.pay_idempotency_key.clone().unwrap_or_default();
        let input = PaymentInput {
            amount,
            payment_method: self.clinic.pay_method.clone(),
            reference_number: {
                let text = self.clinic.pay_reference.trim();
                if text.is_empty() {
                    None
                } else {
                    Some(text.to_string())
                }
            },
        };
        match adapter.record_payment(&self.rt, invoice_id, input, &key) {
            Ok(payment) => {
                self.status = format!("Payment recorded — receipt {}.", payment.receipt_number);
                self.clinic.pay_amount.clear();
                self.clinic.pay_reference.clear();
                self.clinic.pay_idempotency_key = None;
                self.clinic.pay_key_amount.clear();
                self.open_invoice(invoice_id);
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Payment failed: {message}"),
        }
    }
}
