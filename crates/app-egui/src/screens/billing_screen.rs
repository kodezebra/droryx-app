use crate::app::NotesApp;
use crate::components::status::status_badge;
use crate::components::table::{
    cell_pad, data_table, fixed, flex, header_label, header_label_right, link_cell, number_cell,
    table_empty, table_toolbar, text_cell, HEADER_HEIGHT, ROW_HEIGHT,
};
use crate::components::{
    combo_field, empty_hint, field, form_column, form_grid_2, pane_left_width, section_card,
    wide_enough, PANE_BREAKPOINT,
};
use app_core::domain::billing::{PaymentInput, PAYMENT_METHODS};
use uuid::Uuid;

impl NotesApp {
    pub fn show_billing(&mut self, ui: &mut egui::Ui) {
        if !self.ensure_connected(ui) {
            return;
        }
        if wide_enough(ui, PANE_BREAKPOINT) {
            let left_w = pane_left_width(ui.available_width(), 540.0);
            egui_extras::StripBuilder::new(ui)
                .size(egui_extras::Size::exact(left_w))
                .size(egui_extras::Size::remainder())
                .cell_layout(egui::Layout::top_down(egui::Align::LEFT))
                .horizontal(|mut strip| {
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                self.invoices_table(ui, f32::INFINITY);
                            });
                    });
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                self.invoice_detail(ui);
                            });
                    });
                });
        } else {
            self.invoices_table(ui, 300.0);
            ui.add_space(12.0);
            self.invoice_detail(ui);
        }
    }

    fn invoices_table(&mut self, ui: &mut egui::Ui, max_height: f32) {
        let mut open_id: Option<Uuid> = None;
        let selected_inv_id = self.clinic.selected_invoice.as_ref().map(|d| d.invoice.id);
        let total = self.clinic.invoices.len();
        section_card(ui, |ui| {
            table_toolbar(
                ui,
                &format!("Invoices ({total})"),
                &mut self.clinic.invoice_filter,
                "Filter invoice or patient…",
            );
            if self.clinic.invoices.is_empty() {
                empty_hint(
                    ui,
                    "No invoices yet. Open one from a visit after dispensing.",
                );
                return;
            }
            let needle = self.clinic.invoice_filter.trim().to_lowercase();
            let invoices: Vec<_> = self
                .clinic
                .invoices
                .iter()
                .filter(|inv| {
                    if needle.is_empty() {
                        return true;
                    }
                    let name = self
                        .clinic
                        .patients
                        .iter()
                        .find(|p| p.id == inv.patient_id)
                        .map(|p| p.full_name().to_lowercase())
                        .unwrap_or_default();
                    inv.invoice_number.to_lowercase().contains(&needle) || name.contains(&needle)
                })
                .cloned()
                .collect();
            if invoices.is_empty() {
                table_empty(ui, "No invoices match this filter.");
                return;
            }
            data_table(ui)
                .column(fixed(120.0))
                .column(flex().at_least(140.0))
                .column(fixed(104.0))
                .column(fixed(112.0))
                .column(fixed(84.0))
                .max_scroll_height(max_height)
                .header(HEADER_HEIGHT, |mut header| {
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Invoice")));
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Patient")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "Total (UGX)")));
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Status")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "Action")));
                })
                .body(|mut body| {
                    for invoice in &invoices {
                        let name = self
                            .clinic
                            .patients
                            .iter()
                            .find(|p| p.id == invoice.patient_id)
                            .map(|p| p.full_name())
                            .unwrap_or_else(|| "Patient".to_string());
                        let is_selected = selected_inv_id == Some(invoice.id);
                        let tip = format!("{} · {}", invoice.invoice_number, name);
                        body.row(ROW_HEIGHT, |mut row| {
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    if link_cell(ui, &invoice.invoice_number, is_selected, &tip) {
                                        open_id = Some(invoice.id);
                                    }
                                });
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    text_cell(ui, &name, false);
                                });
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    number_cell(ui, &invoice.total.to_string());
                                });
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    status_badge(ui, &invoice.status);
                                });
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if shared_ui::components::secondary_compact(ui, "Open")
                                                .clicked()
                                            {
                                                open_id = Some(invoice.id);
                                            }
                                        },
                                    );
                                });
                            });
                        });
                    }
                });
        });
        if let Some(id) = open_id {
            self.open_invoice(id);
        }
    }

    fn invoice_detail(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            if let Some(encounter_id) = self.clinic.selected_encounter_id {
                if shared_ui::components::primary_button(ui, "Open invoice for current visit")
                    .clicked()
                {
                    self.open_encounter_invoice(encounter_id);
                }
                ui.add_space(12.0);
            }
            let Some(detail) = self.clinic.selected_invoice.clone() else {
                empty_hint(
                    ui,
                    "Select an invoice on the left to see its charges and record a payment.",
                );
                return;
            };
            section_card(ui, |ui| {
                ui.label(
                    shared_ui::components::semibold(format!(
                        "{} — {} UGX outstanding",
                        detail.invoice.invoice_number, detail.balance
                    ))
                    .size(20.0),
                );
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.label("Status:");
                    status_badge(ui, &detail.invoice.status);
                });
                ui.add_space(12.0);
                ui.label(shared_ui::components::semibold("Charges"));
                ui.add_space(6.0);
                if detail.items.is_empty() {
                    ui.label("No charges yet (dispensed medicines appear here automatically).");
                }
                for item in &detail.items {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(&item.description);
                        ui.label(format!(
                            "{} × {} = {}",
                            item.quantity, item.unit_price, item.total
                        ));
                    });
                    ui.add_space(4.0);
                }
                ui.add_space(8.0);
                ui.label(shared_ui::components::semibold("Payments"));
                ui.add_space(6.0);
                if detail.payments.is_empty() {
                    ui.label("No payments recorded yet.");
                }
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
                    ui.add_space(2.0);
                }
            });

            if detail.invoice.status != "PAID" {
                ui.add_space(12.0);
                section_card(ui, |ui| {
                    ui.label(shared_ui::components::semibold("Record payment"));
                    ui.add_space(10.0);
                    form_column(ui, 480.0, |ui| {
                        form_grid_2(ui, |cols| {
                            field(
                                &mut cols[0],
                                "Amount (UGX)",
                                &mut self.clinic.pay_amount,
                                "Whole shillings",
                                true,
                            );
                            combo_field(
                                &mut cols[1],
                                "Method",
                                &mut self.clinic.pay_method,
                                &PAYMENT_METHODS,
                                "pay_method",
                            );
                        });
                        ui.add_space(10.0);
                        field(
                            ui,
                            "Reference",
                            &mut self.clinic.pay_reference,
                            "e.g. MoMo transaction id (optional)",
                            false,
                        );
                        ui.add_space(14.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if shared_ui::components::primary_button(ui, "Record payment").clicked()
                            {
                                self.record_payment(detail.invoice.id);
                            }
                        });
                    });
                });
            }
        });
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
