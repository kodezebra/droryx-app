//! Company-account halves of `ClinicAdapter` (Local services on the
//! host, HTTP via `lan-net` on a client — same pattern as
//! `adapter.rs`). Update uses PUT, mirroring the patients API.

use super::adapter::ClinicAdapter;
use app_core::domain::accounts::{
    AccountPaymentInput, AccountPaymentResult, AccountSummary, BillingAccount, BillingAccountInput,
};
use app_core::domain::billing::InvoiceDetail;
use tokio::runtime::Runtime;
use uuid::Uuid;

impl ClinicAdapter {
    pub fn list_accounts(&self, rt: &Runtime) -> Result<Vec<AccountSummary>, String> {
        match self {
            Self::Local(s) => s.accounts.list_accounts().map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json("/api/v1/accounts"))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn create_account(
        &self,
        rt: &Runtime,
        input: BillingAccountInput,
        key: Option<&str>,
    ) -> Result<BillingAccount, String> {
        match self {
            Self::Local(s) => s
                .accounts
                .create_account(input, &s.actor, key)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json("/api/v1/accounts", &input, key))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn update_account(
        &self,
        rt: &Runtime,
        id: Uuid,
        input: BillingAccountInput,
    ) -> Result<BillingAccount, String> {
        match self {
            Self::Local(s) => s
                .accounts
                .update_account(id, input, &s.actor)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.put_json(&format!("/api/v1/accounts/{id}"), &input))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn list_account_invoices(
        &self,
        rt: &Runtime,
        account_id: Uuid,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<Vec<InvoiceDetail>, String> {
        match self {
            Self::Local(s) => s
                .accounts
                .list_account_invoices(account_id, from, to)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => {
                let mut query: Vec<(&str, &str)> = Vec::new();
                if let Some(f) = from.filter(|v| !v.trim().is_empty()) {
                    query.push(("from", f));
                }
                if let Some(t) = to.filter(|v| !v.trim().is_empty()) {
                    query.push(("to", t));
                }
                rt.block_on(
                    c.get_json_query(&format!("/api/v1/accounts/{account_id}/invoices"), &query),
                )
                .map_err(|e| e.to_string())
            }
        }
    }

    pub fn record_account_payment(
        &self,
        rt: &Runtime,
        account_id: Uuid,
        input: AccountPaymentInput,
        key: &str,
    ) -> Result<AccountPaymentResult, String> {
        match self {
            Self::Local(s) => s
                .accounts
                .record_account_payment(account_id, input, &s.actor, Some(key))
                .map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json(
                    &format!("/api/v1/accounts/{account_id}/payments"),
                    &input,
                    Some(key),
                ))
                .map_err(|e| e.to_string()),
        }
    }
}
