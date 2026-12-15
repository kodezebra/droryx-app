//! Invoices are generated from the encounter's actual services
//! (consultation fee when configured + dispensed medicine snapshots).
//! Payments are idempotent, partial-allowed, and never exceed the
//! computed outstanding balance.

use crate::db::{billing_repo, prescriptions_repo, support, visits_repo};
use crate::domain::billing::*;
use crate::domain::numbering;
use crate::error::{AppError, Result};
use chrono::Utc;
use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Clone)]
pub struct BillingService {
    db: Arc<Mutex<Connection>>,
}

impl BillingService {
    pub fn new(db: Arc<Mutex<Connection>>) -> Self {
        Self { db }
    }

    fn detail_with(conn: &Connection, invoice_id: Uuid) -> Result<InvoiceDetail> {
        let invoice = billing_repo::require_invoice(conn, invoice_id)?;
        let paid = billing_repo::paid_sum(conn, invoice_id)?;
        Ok(InvoiceDetail {
            items: billing_repo::list_items(conn, invoice_id)?,
            payments: billing_repo::list_payments(conn, invoice_id)?,
            balance: invoice.total - paid,
            invoice,
        })
    }

    /// Open (or return) the invoice for an encounter, priced from the
    /// services actually delivered so far.
    pub fn ensure_invoice(&self, encounter_id: Uuid, actor: &str) -> Result<InvoiceDetail> {
        let mut db = self.db.lock().expect("db lock poisoned");
        if let Some(existing) = billing_repo::get_by_encounter(&db, encounter_id)? {
            return Self::detail_with(&db, existing.id);
        }
        let tx = db.transaction()?;
        // Re-check inside the transaction (unique index is the backstop).
        if let Some(existing) = billing_repo::get_by_encounter(&tx, encounter_id)? {
            return Self::detail_with(&tx, existing.id);
        }
        let encounter = visits_repo::require_encounter(&tx, encounter_id)?;
        let year = numbering::today_year();
        let seq = support::next_number(&tx, &format!("invoice:{year}"))?;
        let invoice = Invoice {
            id: Uuid::new_v4(),
            patient_id: encounter.patient_id,
            encounter_id: Some(encounter_id),
            invoice_number: numbering::format_invoice(&year, seq as u64),
            status: INV_UNPAID.to_string(),
            subtotal: 0,
            discount: 0,
            total: 0,
            created_by: Some(actor.to_string()),
            created_at: Utc::now(),
        };
        billing_repo::insert_invoice(&tx, &invoice)?;
        let fee = support::get_setting_i64(&tx, "consultation_fee_ugx", 0)?;
        if fee > 0 {
            billing_repo::insert_item(
                &tx,
                &InvoiceItem {
                    id: Uuid::new_v4(),
                    invoice_id: invoice.id,
                    description: "Consultation".to_string(),
                    item_type: "CONSULTATION".to_string(),
                    reference_id: Some(encounter_id.to_string()),
                    quantity: 1,
                    unit_price: fee,
                    total: fee,
                },
            )?;
        }
        for charge in prescriptions_repo::dispensations_for_encounter(&tx, encounter_id)? {
            billing_repo::insert_item(
                &tx,
                &InvoiceItem {
                    id: Uuid::new_v4(),
                    invoice_id: invoice.id,
                    description: charge.description,
                    item_type: "MEDICINE".to_string(),
                    reference_id: Some(charge.reference_id),
                    quantity: charge.quantity,
                    unit_price: charge.unit_price,
                    total: charge.quantity * charge.unit_price,
                },
            )?;
        }
        let items = billing_repo::list_items(&tx, invoice.id)?;
        let subtotal: i64 = items.iter().map(|i| i.total).sum();
        billing_repo::set_totals(&tx, invoice.id, subtotal, subtotal, INV_UNPAID)?;
        support::audit(
            &tx,
            actor,
            "INVOICE_CREATED",
            "invoice",
            &invoice.id.to_string(),
            Some(invoice.invoice_number.clone()),
        )?;
        let detail = Self::detail_with(&tx, invoice.id)?;
        tx.commit()?;
        Ok(detail)
    }

    pub fn get_invoice(&self, invoice_id: Uuid) -> Result<InvoiceDetail> {
        let db = self.db.lock().expect("db lock poisoned");
        Self::detail_with(&db, invoice_id)
    }

    pub fn list_invoices(&self, status: Option<&str>) -> Result<Vec<Invoice>> {
        let db = self.db.lock().expect("db lock poisoned");
        billing_repo::list_invoices(&db, status)
    }

    pub fn record_payment(
        &self,
        invoice_id: Uuid,
        input: PaymentInput,
        actor: &str,
        idempotency_key: Option<&str>,
    ) -> Result<Payment> {
        let method = validate_payment(&input)?;
        let mut db = self.db.lock().expect("db lock poisoned");
        if let Some(key) = idempotency_key.filter(|k| !k.trim().is_empty()) {
            if let Some(entity_id) = support::find_idempotency(&db, key)? {
                if let Ok(payment_id) = Uuid::parse_str(&entity_id) {
                    if let Some(payment) = billing_repo::get_payment(&db, payment_id)? {
                        return Ok(payment);
                    }
                }
            }
        }
        let tx = db.transaction()?;
        let invoice = billing_repo::require_invoice(&tx, invoice_id)?;
        if invoice.status == INV_PAID {
            return Err(AppError::validation("invoice is already paid"));
        }
        let paid = billing_repo::paid_sum(&tx, invoice_id)?;
        let balance = invoice.total - paid;
        if input.amount > balance {
            return Err(AppError::validation(format!(
                "payment of {} exceeds outstanding balance of {}",
                input.amount, balance
            )));
        }
        let year = numbering::today_year();
        let seq = support::next_number(&tx, &format!("receipt:{year}"))?;
        let payment = Payment {
            id: Uuid::new_v4(),
            invoice_id,
            receipt_number: numbering::format_receipt(&year, seq as u64),
            amount: input.amount,
            payment_method: method,
            reference_number: input
                .reference_number
                .as_ref()
                .map(|r| r.trim().to_string())
                .filter(|r| !r.is_empty()),
            received_by: Some(actor.to_string()),
            created_at: Utc::now(),
        };
        billing_repo::insert_payment(&tx, &payment)?;
        let new_paid = paid + payment.amount;
        billing_repo::set_totals(
            &tx,
            invoice_id,
            invoice.subtotal,
            invoice.total,
            &status_for(invoice.total, new_paid),
        )?;
        support::audit(
            &tx,
            actor,
            "PAYMENT_RECORDED",
            "payment",
            &payment.id.to_string(),
            Some(format!(
                "{} {} {}",
                payment.receipt_number, payment.payment_method, payment.amount
            )),
        )?;
        if let Some(key) = idempotency_key.filter(|k| !k.trim().is_empty()) {
            support::store_idempotency(&tx, key, &payment.id.to_string())?;
        }
        tx.commit()?;
        Ok(payment)
    }
}
