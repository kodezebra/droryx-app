use crate::app::NotesApp;
use crate::components::date_picker::date_field;
use crate::components::{field, form_column, form_grid_2, section_card};

impl NotesApp {
    pub(crate) fn medicine_form(&mut self, ui: &mut egui::Ui) {
        section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Add medicine"));
            ui.add_space(10.0);
            form_column(ui, 560.0, |ui| {
                form_grid_2(ui, |cols| {
                    field(
                        &mut cols[0],
                        "Code",
                        &mut self.clinic.m_code,
                        "e.g. PCM500",
                        true,
                    );
                    field(
                        &mut cols[0],
                        "Generic name",
                        &mut self.clinic.m_generic,
                        "Optional",
                        false,
                    );
                    field(
                        &mut cols[0],
                        "Strength",
                        &mut self.clinic.m_strength,
                        "e.g. 500mg",
                        false,
                    );
                    field(
                        &mut cols[1],
                        "Name",
                        &mut self.clinic.m_name,
                        "e.g. Paracetamol",
                        true,
                    );
                    field(
                        &mut cols[1],
                        "Form",
                        &mut self.clinic.m_form,
                        "e.g. Tablet",
                        false,
                    );
                    field(
                        &mut cols[1],
                        "Unit",
                        &mut self.clinic.m_unit,
                        "e.g. tablet",
                        false,
                    );
                });
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if shared_ui::components::secondary_button(ui, "Add medicine").clicked() {
                        self.add_medicine();
                    }
                });
            });
        });
    }

    pub(crate) fn receive_form(&mut self, ui: &mut egui::Ui) {
        section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Receive stock"));
            ui.add_space(10.0);
            form_column(ui, 560.0, |ui| {
                let medicines = self.clinic.medicines.clone();
                let selected_name = self
                    .clinic
                    .s_medicine_id
                    .and_then(|id| medicines.iter().find(|m| m.medicine.id == id))
                    .map(|m| m.medicine.name.clone())
                    .unwrap_or_else(|| "Choose medicine".to_string());
                ui.vertical(|ui| {
                    shared_ui::components::field_label(ui, "Medicine");
                    ui.add_space(4.0);
                    egui::ComboBox::from_id_salt("receive_medicine")
                        .selected_text(selected_name)
                        .width(ui.available_width())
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
                });
                ui.add_space(10.0);
                form_grid_2(ui, |cols| {
                    field(
                        &mut cols[0],
                        "Batch number",
                        &mut self.clinic.s_batch,
                        "Supplier batch",
                        true,
                    );
                    field(
                        &mut cols[0],
                        "Purchase price (UGX)",
                        &mut self.clinic.s_purchase,
                        "0",
                        false,
                    );
                    field(
                        &mut cols[0],
                        "Quantity",
                        &mut self.clinic.s_quantity,
                        "Whole units",
                        true,
                    );
                    date_field(
                        &mut cols[1],
                        "Expiry date",
                        &mut self.clinic.s_expiry,
                        &mut self.clinic.expiry_picker,
                        true,
                        "expiry_picker",
                    );
                    field(
                        &mut cols[1],
                        "Selling price (UGX)",
                        &mut self.clinic.s_selling,
                        "0",
                        false,
                    );
                });
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if shared_ui::components::primary_button(ui, "Receive stock").clicked() {
                        self.receive_stock();
                    }
                });
            });
        });
    }
}
