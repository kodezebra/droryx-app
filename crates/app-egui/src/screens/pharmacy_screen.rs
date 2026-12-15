use crate::app::NotesApp;
use crate::components::status::status_badge;
use crate::components::table::{
    cell_pad, data_table, fixed, flex, header_label, header_label_right, number_cell,
    number_cell_colored, table_empty, table_toolbar, text_cell, HEADER_HEIGHT, ROW_HEIGHT,
};
use crate::components::{empty_hint, pane_left_width, section_card, wide_enough, PANE_BREAKPOINT};
use crate::screens::clinic_state::PharmacyTab;
use app_core::domain::pharmacy::{MedicineInput, ReceiveStockInput};
use uuid::Uuid;

fn opt(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

impl NotesApp {
    pub fn show_pharmacy(&mut self, ui: &mut egui::Ui) {
        if !self.ensure_connected(ui) {
            return;
        }
        if wide_enough(ui, PANE_BREAKPOINT) {
            let left_w = pane_left_width(ui.available_width(), 520.0);
            egui_extras::StripBuilder::new(ui)
                .size(egui_extras::Size::exact(left_w))
                .size(egui_extras::Size::remainder())
                .cell_layout(egui::Layout::top_down(egui::Align::LEFT))
                .horizontal(|mut strip| {
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                self.pharmacy_tab_bar(ui);
                                ui.add_space(shared_ui::tokens::SPACING.sm);
                                match self.clinic.pharmacy_tab {
                                    PharmacyTab::Stock => self.stock_table(ui, f32::INFINITY),
                                    PharmacyTab::AddMedicine => {
                                        egui::ScrollArea::vertical().show(ui, |ui| {
                                            self.medicine_form(ui);
                                        });
                                    }
                                    PharmacyTab::ReceiveStock => {
                                        egui::ScrollArea::vertical().show(ui, |ui| {
                                            self.receive_form(ui);
                                        });
                                    }
                                }
                            });
                    });
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                self.pending_section(ui);
                            });
                    });
                });
        } else {
            egui::ScrollArea::vertical().show(ui, |ui| {
                crate::components::page(ui, 760.0, |ui| {
                    self.pending_section(ui);
                    ui.add_space(16.0);
                    self.pharmacy_tab_bar(ui);
                    ui.add_space(shared_ui::tokens::SPACING.sm);
                    match self.clinic.pharmacy_tab {
                        PharmacyTab::Stock => self.stock_table(ui, 320.0),
                        PharmacyTab::AddMedicine => self.medicine_form(ui),
                        PharmacyTab::ReceiveStock => self.receive_form(ui),
                    }
                });
            });
        }
    }

    fn pharmacy_tab_bar(&mut self, ui: &mut egui::Ui) {
        let palette = shared_ui::theme::current(ui.ctx());
        ui.horizontal_wrapped(|ui| {
            for (tab, label) in [
                (PharmacyTab::Stock, "Stock"),
                (PharmacyTab::AddMedicine, "Add medicine"),
                (PharmacyTab::ReceiveStock, "Receive stock"),
            ] {
                let active = self.clinic.pharmacy_tab == tab;
                let fill = if active {
                    palette.accent_soft
                } else {
                    palette.surface
                };
                let text_color = if active {
                    palette.accent
                } else {
                    palette.text_muted
                };
                let btn = egui::Button::new(egui::RichText::new(label).color(text_color).strong())
                    .fill(fill)
                    .stroke(egui::Stroke::new(
                        1.0,
                        if active {
                            palette.accent
                        } else {
                            palette.border
                        },
                    ))
                    .corner_radius(egui::CornerRadius::same(shared_ui::tokens::RADII.sm as u8))
                    .min_size(egui::vec2(0.0, 32.0));
                if ui.add(btn).clicked() {
                    self.clinic.pharmacy_tab = tab;
                }
            }
        });
    }

    fn pending_section(&mut self, ui: &mut egui::Ui) {
        ui.label(shared_ui::components::semibold("Prescriptions to dispense").size(18.0));
        ui.add_space(6.0);
        let pending = self.clinic.pending_rx.clone();
        let mut dispense_id: Option<Uuid> = None;
        if pending.is_empty() {
            empty_hint(
                ui,
                "No prescriptions waiting. New ones from consultations appear here automatically.",
            );
            return;
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for view in &pending {
                section_card(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(&view.patient_name).strong());
                        ui.label(&view.patient_number);
                        ui.label(&view.prescription.prescription_number);
                        status_badge(ui, &view.prescription.status);
                    });
                    ui.add_space(6.0);
                    for item in &view.items {
                        let name = self
                            .clinic
                            .medicines
                            .iter()
                            .find(|m| m.medicine.id == item.medicine_id)
                            .map(|m| m.medicine.name.clone())
                            .unwrap_or_else(|| "Medicine".to_string());
                        ui.label(format!(
                            "{name} — {} {} {} {} · prescribed {} · dispensed {}",
                            item.dose,
                            item.route,
                            item.frequency,
                            item.duration,
                            item.quantity,
                            item.quantity_dispensed
                        ));
                    }
                    ui.add_space(10.0);
                    if shared_ui::components::primary_button(ui, "Dispense remaining").clicked() {
                        dispense_id = Some(view.prescription.id);
                    }
                });
                ui.add_space(10.0);
            }
        });
        if let Some(id) = dispense_id {
            self.dispense_prescription(id);
        }
    }

    fn stock_table(&mut self, ui: &mut egui::Ui, max_height: f32) {
        let palette = shared_ui::theme::current(ui.ctx());
        let total = self.clinic.medicines.len();
        section_card(ui, |ui| {
            table_toolbar(
                ui,
                &format!("Stock ({total})"),
                &mut self.clinic.stock_filter,
                "Filter code or name…",
            );
            let needle = self.clinic.stock_filter.trim().to_lowercase();
            let medicines: Vec<_> = self
                .clinic
                .medicines
                .iter()
                .filter(|stock| {
                    needle.is_empty()
                        || stock.medicine.code.to_lowercase().contains(&needle)
                        || stock.medicine.name.to_lowercase().contains(&needle)
                        || stock
                            .medicine
                            .generic_name
                            .as_deref()
                            .unwrap_or("")
                            .to_lowercase()
                            .contains(&needle)
                })
                .cloned()
                .collect();
            if medicines.is_empty() {
                if self.clinic.medicines.is_empty() {
                    table_empty(ui, "No medicines yet. Add one below.");
                } else {
                    table_empty(ui, "No medicines match this filter.");
                }
                return;
            }
            data_table(ui)
                .column(fixed(92.0))
                .column(flex().at_least(160.0))
                .column(fixed(84.0))
                .column(fixed(112.0))
                .max_scroll_height(max_height)
                .header(HEADER_HEIGHT, |mut header| {
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Code")));
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Medicine")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "Stock")));
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Nearest expiry")));
                })
                .body(|mut body| {
                    for stock in &medicines {
                        let mut sub = stock.medicine.unit.clone();
                        if let Some(generic) = &stock.medicine.generic_name {
                            sub.push_str(&format!(" · {generic}"));
                        }
                        let qty_str = stock.quantity_remaining.to_string();
                        let med_tip = match &stock.medicine.generic_name {
                            Some(generic) => {
                                format!(
                                    "{} · {} · {}",
                                    stock.medicine.name, stock.medicine.unit, generic
                                )
                            }
                            None => format!("{} · {}", stock.medicine.name, stock.medicine.unit),
                        };
                        body.row(ROW_HEIGHT, |mut row| {
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    text_cell(ui, &stock.medicine.code, true);
                                });
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    ui.add(egui::Label::new(&stock.medicine.name).truncate())
                                        .on_hover_text(&med_tip);
                                });
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    if stock.quantity_remaining <= 5 {
                                        number_cell_colored(ui, &qty_str, palette.warning.into());
                                    } else {
                                        number_cell(ui, &qty_str);
                                    }
                                });
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    text_cell(
                                        ui,
                                        stock.nearest_expiry.as_deref().unwrap_or("—"),
                                        false,
                                    );
                                });
                            });
                        });
                    }
                });
        });
    }

    fn dispense_prescription(&mut self, prescription_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let key = Uuid::new_v4().to_string();
        match adapter.dispense(&self.rt, prescription_id, &key) {
            Ok(_) => {
                self.status = "Prescription dispensed. Stock updated.".into();
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Dispense failed: {message}"),
        }
    }

    pub(crate) fn add_medicine(&mut self) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let input = MedicineInput {
            code: self.clinic.m_code.clone(),
            name: self.clinic.m_name.clone(),
            generic_name: opt(&self.clinic.m_generic.clone()),
            strength: opt(&self.clinic.m_strength.clone()),
            dosage_form: opt(&self.clinic.m_form.clone()),
            unit: opt(&self.clinic.m_unit.clone()),
        };
        match adapter.create_medicine(&self.rt, input) {
            Ok(_) => {
                self.clinic.m_search.clear();
                self.clinic.m_code.clear();
                self.clinic.m_name.clear();
                self.clinic.m_generic.clear();
                self.clinic.m_strength.clear();
                self.clinic.m_form.clear();
                self.clinic.m_unit.clear();
                self.status = "Medicine added.".into();
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Add medicine failed: {message}"),
        }
    }

    pub(crate) fn receive_stock(&mut self) {
        let (Some(adapter), Some(medicine_id)) = (self.adapter.clone(), self.clinic.s_medicine_id)
        else {
            self.status = "Choose a medicine first.".into();
            return;
        };
        let parse_i64 = |text: &str, field: &str, app: &mut Self| -> Option<i64> {
            match text.trim().parse::<i64>() {
                Ok(v) => Some(v),
                Err(_) => {
                    app.status = format!("{field} must be a whole number.");
                    None
                }
            }
        };
        let Some(quantity) = parse_i64(&self.clinic.s_quantity.clone(), "Quantity", self) else {
            return;
        };
        let Some(purchase) = parse_i64(&self.clinic.s_purchase.clone(), "Purchase price", self)
        else {
            return;
        };
        let Some(selling) = parse_i64(&self.clinic.s_selling.clone(), "Selling price", self) else {
            return;
        };
        let input = ReceiveStockInput {
            medicine_id,
            batch_number: self.clinic.s_batch.clone(),
            expiry_date: self.clinic.s_expiry.clone(),
            purchase_price: purchase,
            selling_price: selling,
            quantity,
        };
        match adapter.receive_stock(&self.rt, input) {
            Ok(_) => {
                self.clinic.s_batch.clear();
                self.clinic.s_purchase.clear();
                self.clinic.s_selling.clear();
                self.clinic.s_quantity.clear();
                self.status = "Stock received.".into();
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Receive stock failed: {message}"),
        }
    }
}
