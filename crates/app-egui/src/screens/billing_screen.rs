use crate::app::NotesApp;
use crate::components::date_picker::date_field;
use crate::components::status::status_badge;
use crate::components::table::{
    cell_pad, data_table, fixed, flex, header_label, header_label_right, link_cell, number_cell,
    table_empty, table_toolbar, text_cell, HEADER_HEIGHT, ROW_HEIGHT,
};
use crate::components::{
    account_field, combo_field, empty_hint, field, form_column, form_grid_2, pane_left_width,
    section_card, wide_enough, PANE_BREAKPOINT,
};
use app_core::domain::billing::PAYMENT_METHODS;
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
            ui.horizontal_wrapped(|ui| {
                for (value, label) in [
                    ("ALL", "All"),
                    ("UNPAID", "Unpaid"),
                    ("PARTIALLY_PAID", "Partial"),
                    ("PAID", "Paid"),
                    ("OVERDUE", "Overdue"),
                ] {
                    let selected = self.clinic.invoice_status_filter.is_empty() && value == "ALL"
                        || self.clinic.invoice_status_filter == value;
                    if ui.selectable_label(selected, label).clicked() {
                        self.clinic.invoice_status_filter = value.to_string();
                    }
                }
            });
            ui.add_space(6.0);
            if self.clinic.invoices.is_empty() {
                empty_hint(
                    ui,
                    "No invoices yet. Open one from a visit after dispensing.",
                );
                return;
            }
            let needle = self.clinic.invoice_filter.trim().to_lowercase();
            let today = chrono::Local::now().format("%Y-%m-%d").to_string();
            let invoices: Vec<_> = self
                .clinic
                .invoices
                .iter()
                .filter(|inv| {
                    let status_ok = match self.clinic.invoice_status_filter.as_str() {
                        "" | "ALL" => true,
                        "OVERDUE" => {
                            inv.status != "PAID"
                                && inv.due_date.as_deref().is_some_and(|d| d < today.as_str())
                        }
                        other => inv.status == other,
                    };
                    if !status_ok {
                        return false;
                    }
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
                        let tip = match &invoice.due_date {
                            Some(due) => {
                                format!("{} · {} · due {}", invoice.invoice_number, name, due)
                            }
                            None => format!("{} · {}", invoice.invoice_number, name),
                        };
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
            let patient_name = self
                .clinic
                .patients
                .iter()
                .find(|p| p.id == detail.invoice.patient_id)
                .map(|p| p.full_name())
                .unwrap_or_else(|| "Patient".to_string());
            let company_name = detail.invoice.billing_account_id.and_then(|id| {
                self.clinic
                    .accounts
                    .iter()
                    .find(|a| a.account.id == id)
                    .map(|a| crate::components::billing_account_label(&a.account))
            });
            let today = chrono::Local::now().format("%Y-%m-%d").to_string();
            let overdue = detail.invoice.status != "PAID"
                && detail
                    .invoice
                    .due_date
                    .as_deref()
                    .is_some_and(|d| d < today.as_str());
            section_card(ui, |ui| {
                ui.label(
                    shared_ui::components::semibold(format!(
                        "{} — {}",
                        detail.invoice.invoice_number, patient_name
                    ))
                    .size(20.0),
                );
                ui.add_space(4.0);
                let inv = &detail.invoice;
                let money_row = |ui: &mut egui::Ui, label: &str, value: String, bold: bool| {
                    ui.horizontal(|ui| {
                        ui.label(format!("{label}:"));
                        if bold {
                            ui.label(shared_ui::components::semibold(value));
                        } else {
                            ui.label(value);
                        }
                    });
                    ui.add_space(2.0);
                };
                money_row(ui, "Subtotal", format!("{} UGX", inv.subtotal), false);
                money_row(
                    ui,
                    "Discount",
                    if inv.discount > 0 {
                        match &inv.discount_reason {
                            Some(reason) => format!("-{} UGX · {}", inv.discount, reason),
                            None => format!("-{} UGX", inv.discount),
                        }
                    } else {
                        "0 UGX".to_string()
                    },
                    false,
                );
                money_row(ui, "Total", format!("{} UGX", inv.total), true);
                money_row(
                    ui,
                    "Paid so far",
                    format!("{} UGX", detail.paid_total),
                    false,
                );
                money_row(ui, "Balance due", format!("{} UGX", detail.balance), true);
                ui.horizontal(|ui| {
                    ui.label("Status:");
                    status_badge(ui, &detail.invoice.status);
                    if overdue {
                        ui.label(shared_ui::components::semibold("Overdue"));
                    }
                });
                if let Some(due) = &inv.due_date {
                    ui.label(format!("Due date: {due}"));
                }
                if let Some(company) = &company_name {
                    ui.label(format!("Billed to: {company}"));
                }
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
                        "{} · {} · {} UGX{}{}",
                        payment.receipt_number,
                        payment.payment_method,
                        payment.amount,
                        if payment.account_payment_id.is_some() {
                            " · company payment"
                        } else {
                            ""
                        },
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
                    ui.label(shared_ui::components::semibold("Discount"));
                    ui.add_space(10.0);
                    form_column(ui, 480.0, |ui| {
                        form_grid_2(ui, |cols| {
                            field(
                                &mut cols[0],
                                "Discount (UGX)",
                                &mut self.clinic.pay_discount,
                                "Flat amount off, e.g. 5000",
                                false,
                            );
                            field(
                                &mut cols[1],
                                "Reason (optional)",
                                &mut self.clinic.pay_discount_reason,
                                "e.g. Staff family",
                                false,
                            );
                        });
                        ui.add_space(10.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if shared_ui::components::primary_button(ui, "Apply discount").clicked()
                            {
                                self.apply_discount(detail.invoice.id);
                            }
                        });
                    });
                });

                ui.add_space(12.0);
                section_card(ui, |ui| {
                    ui.label(shared_ui::components::semibold(
                        "Bill to company / due date",
                    ));
                    ui.add_space(10.0);
                    form_column(ui, 480.0, |ui| {
                        account_field(
                            ui,
                            "Bill to",
                            &mut self.clinic.pay_bill_account,
                            &self.clinic.accounts,
                            "pay_bill_account",
                        );
                        shared_ui::components::caption(
                            ui,
                            "Picking a company sets the due date from \
                             its terms (month end, Net 15/30…).",
                        );
                        ui.add_space(8.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if shared_ui::components::primary_button(ui, "Set company").clicked() {
                                self.assign_invoice_account(detail.invoice.id);
                            }
                        });
                        ui.add_space(12.0);
                        date_field(
                            ui,
                            "Due date (promised by)",
                            &mut self.clinic.pay_due_date,
                            &mut self.clinic.pay_due_picker,
                            false,
                            "pay_due",
                        );
                        ui.add_space(8.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if shared_ui::components::primary_button(ui, "Set due date").clicked() {
                                self.set_invoice_due_date(detail.invoice.id);
                            }
                        });
                    });
                });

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
                        ui.horizontal(|ui| {
                            if shared_ui::components::secondary_compact(
                                ui,
                                "Fill remaining balance",
                            )
                            .clicked()
                            {
                                self.clinic.pay_amount = detail.balance.to_string();
                            }
                        });
                        shared_ui::components::caption(
                            ui,
                            "Paying part now is fine — record the rest \
                             later. Split tender (Cash + MoMo): record \
                             one amount, then the other.",
                        );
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
}
