//! Company-account forms and actions: the new/edit account form,
//! lump-sum payment card, statement card, and their handlers.
//! See `accounts_screen.rs` for the list + detail rendering.

fn opt(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

use crate::app::NotesApp;
use crate::components::date_picker::date_field;
use crate::components::{combo_field, empty_hint, field, form_column, form_grid_2, section_card};
use app_core::domain::accounts::{
    AccountPaymentInput, BillingAccount, BillingAccountInput, ACCOUNT_TYPES, PAYMENT_TERMS,
};
use app_core::domain::billing::PAYMENT_METHODS;
use uuid::Uuid;

impl NotesApp {
    pub(crate) fn account_form(&mut self, ui: &mut egui::Ui) {
        section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Company account"));
            ui.add_space(10.0);
            form_column(ui, 560.0, |ui| {
                form_grid_2(ui, |cols| {
                    field(
                        &mut cols[0],
                        "Name",
                        &mut self.clinic.acct_name,
                        "e.g. Acme Ltd",
                        true,
                    );
                    combo_field(
                        &mut cols[0],
                        "Type",
                        &mut self.clinic.acct_type,
                        &ACCOUNT_TYPES,
                        "acct_type",
                    );
                    field(
                        &mut cols[0],
                        "Contact",
                        &mut self.clinic.acct_contact,
                        "Person (optional)",
                        false,
                    );
                    field(
                        &mut cols[0],
                        "Phone",
                        &mut self.clinic.acct_phone,
                        "07… (optional)",
                        false,
                    );
                    combo_field(
                        &mut cols[1],
                        "Payment terms",
                        &mut self.clinic.acct_terms,
                        &PAYMENT_TERMS,
                        "acct_terms",
                    );
                    field(
                        &mut cols[1],
                        "Custom days",
                        &mut self.clinic.acct_terms_days,
                        "Only for Custom days, e.g. 14",
                        false,
                    );
                    combo_field(
                        &mut cols[1],
                        "Status",
                        &mut self.clinic.acct_active,
                        &["Active", "Inactive"],
                        "acct_active",
                    );
                });
                ui.add_space(8.0);
                field(ui, "Notes", &mut self.clinic.acct_notes, "Optional", false);
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if shared_ui::components::secondary_compact(ui, "New account").clicked() {
                        self.clear_account_form();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if shared_ui::components::primary_button(ui, "Save account").clicked() {
                            self.save_account();
                        }
                    });
                });
            });
        });
    }

    pub(crate) fn account_payment_card(&mut self, ui: &mut egui::Ui, account: &BillingAccount) {
        section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Record company payment"));
            ui.add_space(10.0);
            if !account.active {
                shared_ui::components::caption(
                    ui,
                    "This account is inactive. Reactivate it above to record payments.",
                );
                return;
            }
            shared_ui::components::caption(
                ui,
                "One lump sum pays the oldest open invoices first. \
                 Anything extra stays as account credit.",
            );
            ui.add_space(8.0);
            form_column(ui, 480.0, |ui| {
                form_grid_2(ui, |cols| {
                    field(
                        &mut cols[0],
                        "Amount received (UGX)",
                        &mut self.clinic.acct_pay_amount,
                        "Whole shillings",
                        true,
                    );
                    combo_field(
                        &mut cols[1],
                        "Method",
                        &mut self.clinic.acct_pay_method,
                        &PAYMENT_METHODS,
                        "acct_pay_method",
                    );
                });
                ui.add_space(10.0);
                field(
                    ui,
                    "Reference",
                    &mut self.clinic.acct_pay_reference,
                    "e.g. bank transfer ref (optional)",
                    false,
                );
                ui.add_space(14.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if shared_ui::components::primary_button(ui, "Record payment").clicked() {
                        self.record_account_payment(account.id);
                    }
                });
            });
        });
    }

    pub(crate) fn account_statement_card(&mut self, ui: &mut egui::Ui) {
        section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Statement"));
            ui.add_space(10.0);
            form_column(ui, 480.0, |ui| {
                form_grid_2(ui, |cols| {
                    date_field(
                        &mut cols[0],
                        "From",
                        &mut self.clinic.stmt_from,
                        &mut self.clinic.stmt_from_picker,
                        false,
                        "stmt_from",
                    );
                    date_field(
                        &mut cols[1],
                        "To",
                        &mut self.clinic.stmt_to,
                        &mut self.clinic.stmt_to_picker,
                        false,
                        "stmt_to",
                    );
                });
                ui.add_space(8.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if shared_ui::components::secondary_compact(ui, "Show statement").clicked() {
                        self.load_account_invoices();
                    }
                });
            });
            ui.add_space(10.0);
            let rows = self.clinic.account_invoices.clone();
            if rows.is_empty() {
                empty_hint(ui, "No invoices in this statement range yet.");
                return;
            }
            let mut billed = 0i64;
            let mut paid = 0i64;
            let mut balance = 0i64;
            for detail in &rows {
                billed += detail.invoice.total;
                paid += detail.paid_total;
                balance += detail.balance;
                let name = self
                    .clinic
                    .patients
                    .iter()
                    .find(|p| p.id == detail.invoice.patient_id)
                    .map(|p| p.full_name())
                    .unwrap_or_else(|| "Patient".to_string());
                ui.horizontal_wrapped(|ui| {
                    ui.label(detail.invoice.created_at.format("%Y-%m-%d").to_string());
                    ui.label(&detail.invoice.invoice_number);
                    ui.label(&name);
                    ui.label(format!(
                        "Total {} · Paid {} · Balance {}",
                        detail.invoice.total, detail.paid_total, detail.balance
                    ));
                });
                ui.add_space(4.0);
            }
            ui.label(shared_ui::components::semibold(format!(
                "Billed {billed} UGX · Paid {paid} UGX · Balance {balance} UGX"
            )));
        });
    }

    pub(crate) fn fill_account_form(&mut self, account: &BillingAccount) {
        self.clinic.editing_account_id = Some(account.id);
        self.clinic.acct_name.clone_from(&account.name);
        self.clinic.acct_type.clone_from(&account.account_type);
        self.clinic.acct_contact = account.contact_person.clone().unwrap_or_default();
        self.clinic.acct_phone = account.phone.clone().unwrap_or_default();
        self.clinic.acct_terms.clone_from(&account.payment_terms);
        self.clinic.acct_terms_days = account
            .terms_days
            .map(|d| d.to_string())
            .unwrap_or_default();
        self.clinic.acct_notes = account.notes.clone().unwrap_or_default();
        self.clinic.acct_active = if account.active {
            "Active".into()
        } else {
            "Inactive".into()
        };
    }

    fn clear_account_form(&mut self) {
        self.clinic.editing_account_id = None;
        self.clinic.acct_name.clear();
        self.clinic.acct_type.clear();
        self.clinic.acct_contact.clear();
        self.clinic.acct_phone.clear();
        self.clinic.acct_terms.clear();
        self.clinic.acct_terms_days.clear();
        self.clinic.acct_notes.clear();
        self.clinic.acct_active.clear();
        self.clinic.selected_account_id = None;
        self.clinic.account_invoices.clear();
    }

    fn save_account(&mut self) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let c = &self.clinic;
        let terms_days = if c.acct_terms.trim().eq_ignore_ascii_case("CUSTOM_DAYS") {
            match c.acct_terms_days.trim().parse::<i64>() {
                Ok(days) => Some(days),
                Err(_) => {
                    self.status = "Custom days must be a whole number.".into();
                    return;
                }
            }
        } else {
            None
        };
        let input = BillingAccountInput {
            name: c.acct_name.clone(),
            account_type: c.acct_type.clone(),
            contact_person: opt(&c.acct_contact),
            phone: opt(&c.acct_phone),
            payment_terms: c.acct_terms.clone(),
            terms_days,
            notes: opt(&c.acct_notes),
            active: c.acct_active != "Inactive",
        };
        let result = match self.clinic.editing_account_id {
            Some(id) => adapter.update_account(&self.rt, id, input),
            None => {
                let key = Uuid::new_v4().to_string();
                adapter.create_account(&self.rt, input, Some(&key))
            }
        };
        match result {
            Ok(account) => {
                self.status = format!("Saved {} ({}).", account.account_number, account.name);
                self.clinic.selected_account_id = Some(account.id);
                self.fill_account_form(&account);
                self.load_account_invoices();
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Save account failed: {message}"),
        }
    }

    fn record_account_payment(&mut self, account_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let Ok(amount) = self.clinic.acct_pay_amount.trim().parse::<i64>() else {
            self.status = "Amount must be a whole number of shillings.".into();
            return;
        };
        // One idempotency key per entered payment, like desk payments.
        let sig = format!(
            "{}|{}|{}|{}",
            account_id,
            self.clinic.acct_pay_amount,
            self.clinic.acct_pay_method,
            self.clinic.acct_pay_reference
        );
        if self.clinic.acct_pay_key_sig != sig || self.clinic.acct_pay_idempotency_key.is_none() {
            self.clinic.acct_pay_idempotency_key = Some(Uuid::new_v4().to_string());
            self.clinic.acct_pay_key_sig = sig;
        }
        let key = self
            .clinic
            .acct_pay_idempotency_key
            .clone()
            .unwrap_or_default();
        let input = AccountPaymentInput {
            amount,
            payment_method: self.clinic.acct_pay_method.clone(),
            reference_number: opt(&self.clinic.acct_pay_reference),
        };
        match adapter.record_account_payment(&self.rt, account_id, input, &key) {
            Ok(result) => {
                self.status = format!(
                    "Recorded {} — {} invoice(s) settled, {} UGX credit left.",
                    result.payment.receipt_number,
                    result.allocations.len(),
                    result.credit_remaining
                );
                self.clinic.acct_pay_amount.clear();
                self.clinic.acct_pay_reference.clear();
                self.clinic.acct_pay_idempotency_key = None;
                self.clinic.acct_pay_key_sig.clear();
                self.load_account_invoices();
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Company payment failed: {message}"),
        }
    }
}
