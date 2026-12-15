//! Company/client house accounts: list, account form, lump-sum
//! payment (allocates oldest invoices first), and the live
//! statement view. Same two-pane pattern as billing; the right
//! pane scrolls vertically, never horizontally.

use crate::app::NotesApp;
use crate::components::{
    billing_account_label, empty_hint, pane_left_width, section_card, wide_enough, PANE_BREAKPOINT,
};
use app_core::domain::accounts::terms_label;
use uuid::Uuid;

impl NotesApp {
    pub fn show_accounts(&mut self, ui: &mut egui::Ui) {
        if !self.ensure_connected(ui) {
            return;
        }
        if wide_enough(ui, PANE_BREAKPOINT) {
            let left_w = pane_left_width(ui.available_width(), 480.0);
            egui_extras::StripBuilder::new(ui)
                .size(egui_extras::Size::exact(left_w))
                .size(egui_extras::Size::remainder())
                .cell_layout(egui::Layout::top_down(egui::Align::LEFT))
                .horizontal(|mut strip| {
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                self.accounts_table(ui, f32::INFINITY);
                            });
                    });
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                self.account_detail(ui);
                            });
                    });
                });
        } else {
            self.accounts_table(ui, 300.0);
            ui.add_space(12.0);
            self.account_detail(ui);
        }
    }

    fn accounts_table(&mut self, ui: &mut egui::Ui, max_height: f32) {
        let selected_id = self.clinic.selected_account_id;
        let mut open_id: Option<Uuid> = None;
        let accounts = self.clinic.accounts.clone();
        let filter = self.clinic.acct_filter.trim().to_lowercase();
        section_card(ui, |ui| {
            crate::components::table::table_toolbar(
                ui,
                &format!("Company accounts ({})", accounts.len()),
                &mut self.clinic.acct_filter,
                "Filter company…",
            );
            if accounts.is_empty() {
                empty_hint(
                    ui,
                    "No company accounts yet. Add one with the form on the right.",
                );
                return;
            }
            egui::ScrollArea::vertical()
                .max_height(max_height)
                .show(ui, |ui| {
                    for summary in &accounts {
                        let account = &summary.account;
                        let haystack =
                            format!("{} {}", account.account_number, account.name.to_lowercase());
                        if !filter.is_empty() && !haystack.contains(&filter) {
                            continue;
                        }
                        let selected = selected_id == Some(account.id);
                        let label = billing_account_label(account);
                        if ui.selectable_label(selected, label).clicked() {
                            open_id = Some(account.id);
                        }
                        ui.label(format!(
                            "{} · owed {} UGX{}",
                            terms_label(&account.payment_terms, account.terms_days),
                            summary.balance_owed,
                            if summary.overdue_count > 0 {
                                format!(" · {} overdue", summary.overdue_count)
                            } else {
                                String::new()
                            }
                        ));
                        if summary.unallocated_credit > 0 {
                            ui.label(format!("Credit: {} UGX", summary.unallocated_credit));
                        }
                        ui.add_space(8.0);
                    }
                });
        });
        if let Some(id) = open_id {
            self.select_account(id);
        }
    }

    fn account_detail(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            self.account_form(ui);
            ui.add_space(12.0);
            let Some(summary) = self.clinic.selected_account_id.and_then(|id| {
                self.clinic
                    .accounts
                    .iter()
                    .find(|s| s.account.id == id)
                    .cloned()
            }) else {
                empty_hint(
                    ui,
                    "Select a company account on the left to see its balance, \
                     record a lump-sum payment, or view its statement.",
                );
                return;
            };
            let account = &summary.account;
            section_card(ui, |ui| {
                ui.label(
                    shared_ui::components::semibold(format!(
                        "{} — {}",
                        account.account_number, account.name
                    ))
                    .size(20.0),
                );
                ui.add_space(4.0);
                ui.label(format!(
                    "{} · terms: {} · {}",
                    account.account_type,
                    terms_label(&account.payment_terms, account.terms_days),
                    if account.active { "Active" } else { "Inactive" }
                ));
                if let Some(contact) = &account.contact_person {
                    ui.label(format!("Contact: {contact}"));
                }
                if let Some(phone) = &account.phone {
                    ui.label(format!("Phone: {phone}"));
                }
                if let Some(notes) = &account.notes {
                    ui.label(format!("Notes: {notes}"));
                }
                ui.add_space(6.0);
                ui.label(format!("Total billed: {} UGX", summary.total_billed));
                ui.label(format!("Total paid: {} UGX", summary.total_paid));
                ui.label(shared_ui::components::semibold(format!(
                    "Balance owed: {} UGX",
                    summary.balance_owed
                )));
                ui.label(format!(
                    "Unallocated credit: {} UGX",
                    summary.unallocated_credit
                ));
                ui.label(format!(
                    "Open invoices: {} · Overdue: {}",
                    summary.open_invoice_count, summary.overdue_count
                ));
            });
            ui.add_space(12.0);
            self.account_payment_card(ui, &summary.account);
            ui.add_space(12.0);
            self.account_statement_card(ui);
        });
    }

    fn select_account(&mut self, id: Uuid) {
        self.clinic.selected_account_id = Some(id);
        let account = self
            .clinic
            .accounts
            .iter()
            .find(|s| s.account.id == id)
            .map(|s| s.account.clone());
        if let Some(account) = &account {
            self.fill_account_form(account);
        }
        self.clinic.acct_pay_amount.clear();
        self.clinic.acct_pay_reference.clear();
        self.clinic.acct_pay_idempotency_key = None;
        self.clinic.acct_pay_key_sig.clear();
        self.load_account_invoices();
    }

    pub(crate) fn load_account_invoices(&mut self) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let Some(id) = self.clinic.selected_account_id else {
            return;
        };
        let from = self.clinic.stmt_from.trim().to_string();
        let to = self.clinic.stmt_to.trim().to_string();
        match adapter.list_account_invoices(
            &self.rt,
            id,
            if from.is_empty() {
                None
            } else {
                Some(from.as_str())
            },
            if to.is_empty() {
                None
            } else {
                Some(to.as_str())
            },
        ) {
            Ok(rows) => self.clinic.account_invoices = rows,
            Err(message) => self.status = format!("Load statement failed: {message}"),
        }
    }
}
