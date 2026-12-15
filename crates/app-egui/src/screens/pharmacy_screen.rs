use crate::app::NotesApp;
use crate::components::{empty_hint, label_row};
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
        ui.heading("Pharmacy");
        ui.add_space(8.0);

        // Dispense queue.
        ui.label(shared_ui::components::semibold("Prescriptions to dispense").size(18.0));
        ui.add_space(6.0);
        let pending = self.clinic.pending_rx.clone();
        let mut dispense_id: Option<Uuid> = None;
        if pending.is_empty() {
            empty_hint(
                ui,
                "No prescriptions waiting. New ones from consultations appear here automatically.",
            );
        } else {
            egui::ScrollArea::vertical()
                .max_height(260.0)
                .show(ui, |ui| {
                    for view in &pending {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(&view.patient_name).strong());
                                ui.label(&view.patient_number);
                                ui.label(&view.prescription.prescription_number);
                                ui.label(&view.prescription.status);
                            });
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
                            if shared_ui::components::primary_compact(ui, "Dispense remaining")
                                .clicked()
                            {
                                dispense_id = Some(view.prescription.id);
                            }
                        });
                        ui.add_space(6.0);
                    }
                });
        }
        if let Some(id) = dispense_id {
            self.dispense_prescription(id);
        }

        ui.add_space(16.0);
        ui.label(shared_ui::components::semibold("Stock").size(18.0));
        ui.add_space(6.0);
        let medicines = self.clinic.medicines.clone();
        if medicines.is_empty() {
            ui.label("No medicines yet. Add one below.");
        } else {
            for stock in &medicines {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&stock.medicine.code).strong());
                    ui.label(format!(
                        "{} — {} remaining{}",
                        stock.medicine.name,
                        stock.quantity_remaining,
                        stock
                            .nearest_expiry
                            .as_ref()
                            .map(|e| format!(" · nearest expiry {e}"))
                            .unwrap_or_default()
                    ));
                });
            }
        }

        ui.add_space(16.0);
        ui.label(shared_ui::components::semibold("Add medicine").size(18.0));
        ui.horizontal_wrapped(|ui| {
            label_row(ui, "Code", &mut self.clinic.m_code);
            label_row(ui, "Name", &mut self.clinic.m_name);
            label_row(ui, "Generic name", &mut self.clinic.m_generic);
            label_row(ui, "Strength", &mut self.clinic.m_strength);
            label_row(ui, "Form", &mut self.clinic.m_form);
            label_row(ui, "Unit", &mut self.clinic.m_unit);
        });
        if shared_ui::components::secondary_button(ui, "Add medicine").clicked() {
            self.add_medicine();
        }

        ui.add_space(16.0);
        ui.label(shared_ui::components::semibold("Receive stock").size(18.0));
        let selected_name = self
            .clinic
            .s_medicine_id
            .and_then(|id| medicines.iter().find(|m| m.medicine.id == id))
            .map(|m| m.medicine.name.clone())
            .unwrap_or_else(|| "Choose medicine".to_string());
        egui::ComboBox::from_id_salt("receive_medicine")
            .selected_text(selected_name)
            .show_ui(ui, |ui| {
                for stock in &medicines {
                    let id = stock.medicine.id;
                    if ui
                        .selectable_label(
                            self.clinic.s_medicine_id == Some(id),
                            &stock.medicine.name,
                        )
                        .clicked()
                    {
                        self.clinic.s_medicine_id = Some(id);
                    }
                }
            });
        ui.horizontal_wrapped(|ui| {
            label_row(ui, "Batch number", &mut self.clinic.s_batch);
            label_row(ui, "Expiry (YYYY-MM-DD)", &mut self.clinic.s_expiry);
            label_row(ui, "Purchase price (UGX)", &mut self.clinic.s_purchase);
            label_row(ui, "Selling price (UGX)", &mut self.clinic.s_selling);
            label_row(ui, "Quantity", &mut self.clinic.s_quantity);
        });
        if shared_ui::components::primary_button(ui, "Receive stock").clicked() {
            self.receive_stock();
        }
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

    fn add_medicine(&mut self) {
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

    fn receive_stock(&mut self) {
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
