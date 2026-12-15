use crate::app::NotesApp;
use crate::components::{empty_hint, label_row};
use app_core::domain::billing::{PaymentInput, PAYMENT_METHODS};
use uuid::Uuid;

impl NotesApp {
    pub fn show_billing(&mut self, ui: &mut egui::Ui) {
        if !self.ensure_connected(ui) {
            return;
        }
        ui.heading("Billing");
        ui.add_space(8.0);

        if let Some(encounter_id) = self.clinic.selected_encounter_id {
            if shared_ui::components::primary_button(ui, "Open invoice for current visit").clicked()
            {
                self.open_encounter_invoice(encounter_id);
            }
            ui.add_space(8.0);
        }

        let invoices = self.clinic.invoices.clone();
        let mut open_id: Option<Uuid> = None;
        if invoices.is_empty() {
            empty_hint(
                ui,
                "No invoices yet. Open one from a visit after dispensing.",
            );
        } else {
            egui::ScrollArea::vertical()
                .max_height(240.0)
                .show(ui, |ui| {
                    for invoice in &invoices {
                        let name = self
                            .clinic
                            .patients
                            .iter()
                            .find(|p| p.id == invoice.patient_id)
                            .map(|p| p.full_name())
                            .unwrap_or_else(|| "Patient".to_string());
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&invoice.invoice_number).strong());
                            ui.label(name);
                            ui.label(format!("{} UGX", invoice.total));
                            ui.label(&invoice.status);
                            if shared_ui::components::secondary_compact(ui, "Open").clicked() {
                                open_id = Some(invoice.id);
                            }
                        });
                        ui.add_space(4.0);
                    }
                });
        }
        if let Some(id) = open_id {
            self.open_invoice(id);
        }

        if let Some(detail) = self.clinic.selected_invoice.clone() {
            ui.add_space(16.0);
            ui.label(
                shared_ui::components::semibold(format!(
                    "{} — {} UGX outstanding",
                    detail.invoice.invoice_number, detail.balance
                ))
                .size(18.0),
            );
            ui.add_space(6.0);
            for item in &detail.items {
                ui.label(format!(
                    "{} · {} × {} = {}",
                    item.description, item.quantity, item.unit_price, item.total
                ));
            }
            if detail.items.is_empty() {
                ui.label("No charges yet (dispensed medicines appear here automatically).");
            }
            ui.add_space(8.0);
            for payment in &detail.payments {
                ui.label(format!(
                    "{} · {} · {} UGX{}",
                    payment.receipt_number,
                    payment.payment_method,
                    payment.amount,
                    payment
                        .reference_number
                        .as_ref()
                        .map(|r| format!(" · ref {r}"))
                        .unwrap_or_default()
                ));
            }

            if detail.invoice.status != "PAID" {
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    label_row(ui, "Amount (UGX)", &mut self.clinic.pay_amount);
                    label_row(ui, "Reference", &mut self.clinic.pay_reference);
                });
                let methods = PAYMENT_METHODS;
                egui::ComboBox::from_id_salt("pay_method")
                    .selected_text(self.clinic.pay_method.clone())
                    .show_ui(ui, |ui| {
                        for method in methods {
                            if ui
                                .selectable_label(self.clinic.pay_method == method, method)
                                .clicked()
                            {
                                self.clinic.pay_method = method.to_string();
                            }
                        }
                    });
                if shared_ui::components::primary_button(ui, "Record payment").clicked() {
                    self.record_payment(detail.invoice.id);
                }
            }
        }
    }

    fn open_encounter_invoice(&mut self, encounter_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        match adapter.ensure_invoice(&self.rt, encounter_id) {
            Ok(detail) => {
                self.status = format!("Invoice {} opened.", detail.invoice.invoice_number);
                self.clinic.selected_invoice = Some(detail);
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Open invoice failed: {message}"),
        }
    }

    fn open_invoice(&mut self, invoice_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        match adapter.get_invoice(&self.rt, invoice_id) {
            Ok(detail) => self.clinic.selected_invoice = Some(detail),
            Err(message) => self.status = format!("Load invoice failed: {message}"),
        }
    }

    fn record_payment(&mut self, invoice_id: Uuid) {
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
