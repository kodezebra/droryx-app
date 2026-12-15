//! Billing: invoices generated from actual encounter services,
//! payments (partial allowed), computed balances.

use crate::error::{AppError, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const INV_UNPAID: &str = "UNPAID";
pub const INV_PARTIAL: &str = "PARTIALLY_PAID";
pub const INV_PAID: &str = "PAID";

pub const PAYMENT_METHODS: [&str; 5] = ["CASH", "MTN_MOMO", "AIRTEL_MONEY", "BANK", "CARD"];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Invoice {
    pub id: Uuid,
    pub patient_id: Uuid,
    pub encounter_id: Option<Uuid>,
    pub invoice_number: String,
    pub status: String,
    pub subtotal: i64,
    pub discount: i64,
    pub total: i64,
    pub created_by: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InvoiceItem {
    pub id: Uuid,
    pub invoice_id: Uuid,
    /// Snapshot: later price/name changes never rewrite old invoices.
    pub description: String,
    pub item_type: String,
    pub reference_id: Option<String>,
    pub quantity: i64,
    pub unit_price: i64,
    pub total: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Payment {
    pub id: Uuid,
    pub invoice_id: Uuid,
    pub receipt_number: String,
    pub amount: i64,
    pub payment_method: String,
    pub reference_number: Option<String>,
    pub received_by: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PaymentInput {
    /// Whole UGX.
    pub amount: i64,
    pub payment_method: String,
    #[serde(default)]
    pub reference_number: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InvoiceDetail {
    pub invoice: Invoice,
    pub items: Vec<InvoiceItem>,
    pub payments: Vec<Payment>,
    /// total − valid payments, computed (never stored).
    pub balance: i64,
}

pub fn validate_payment(input: &PaymentInput) -> Result<String> {
    if input.amount <= 0 {
        return Err(AppError::validation("amount must be positive"));
    }
    let method = input.payment_method.trim().to_uppercase();
    if !PAYMENT_METHODS.contains(&method.as_str()) {
        return Err(AppError::validation(format!(
            "payment method must be one of {}",
            PAYMENT_METHODS.join(", ")
        )));
    }
    Ok(method)
}

/// Invoice status from total vs paid so far.
pub fn status_for(total: i64, paid: i64) -> String {
    if paid <= 0 {
        INV_UNPAID.to_string()
    } else if paid >= total {
        INV_PAID.to_string()
    } else {
        INV_PARTIAL.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payment_validation() {
        let ok = PaymentInput {
            amount: 1000,
            payment_method: "mtN_momo".into(),
            reference_number: None,
        };
        assert_eq!(validate_payment(&ok).unwrap(), "MTN_MOMO");
        assert!(validate_payment(&PaymentInput {
            amount: 0,
            ..Default::default()
        })
        .is_err());
    }

    #[test]
    fn status_transitions() {
        assert_eq!(status_for(100, 0), INV_UNPAID);
        assert_eq!(status_for(100, 40), INV_PARTIAL);
        assert_eq!(status_for(100, 100), INV_PAID);
    }
}
