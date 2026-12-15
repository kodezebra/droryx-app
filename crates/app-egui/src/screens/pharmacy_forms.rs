use crate::app::NotesApp;
use crate::components::date_picker::date_field;
use crate::components::{chip_toggle, field, form_column, form_grid_2, section_card};
use crate::screens::clinical_catalog::{medicine_search_matches, search_common_medicines};

impl NotesApp {
    pub(crate) fn medicine_form(&mut self, ui: &mut egui::Ui) {
        section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Add medicine"));
            ui.add_space(10.0);
            let duplicate_code = {
                let code = self.clinic.m_code.trim().to_string();
                !code.is_empty()
                    && self
                        .clinic
                        .medicines
                        .iter()
                        .any(|s| s.medicine.code.eq_ignore_ascii_case(&code))
            };
            form_column(ui, 560.0, |ui| {
                field(
                    ui,
                    "Search common medicines",
                    &mut self.clinic.m_search,
                    "Type name, brand or class — e.g. panadol, coartem…",
                    true,
                );
                let matches = search_common_medicines(&self.clinic.m_search);
                if !matches.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        for common in matches {
                            let label = if common.strength.is_empty() {
                                common.name.to_string()
                            } else {
                                format!("{} {}", common.name, common.strength)
                            };
                            if chip_toggle(ui, &label, false) {
                                self.clinic.m_code = common.code.to_string();
                                self.clinic.m_name = common.name.to_string();
                                self.clinic.m_generic = common.generic_name.to_string();
                                self.clinic.m_strength = common.strength.to_string();
                                self.clinic.m_form = common.dosage_form.to_string();
                                self.clinic.m_unit = common.unit.to_string();
                            }
                        }
                    });
                }
                if duplicate_code {
                    shared_ui::components::caption(
                        ui,
                        "A medicine with this code is already in the catalogue.",
                    );
                }
                ui.add_space(6.0);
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
                    .map(|m| m.medicine.name.clone());
                field(
                    ui,
                    "Medicine",
                    &mut self.clinic.s_search,
                    "Type name, code or generic…",
                    true,
                );
                let needle = self.clinic.s_search.trim().to_lowercase();
                let matches: Vec<_> = medicines
                    .iter()
                    .filter(|stock| {
                        medicine_search_matches(
                            &stock.medicine.name,
                            &stock.medicine.code,
                            stock.medicine.generic_name.as_deref(),
                            &needle,
                        )
                    })
                    .take(6)
                    .collect();
                ui.horizontal_wrapped(|ui| {
                    for stock in matches {
                        let id = stock.medicine.id;
                        let active = self.clinic.s_medicine_id == Some(id);
                        let label =
                            format!("{} ({})", stock.medicine.name, stock.quantity_remaining);
                        if chip_toggle(ui, &label, active) {
                            self.clinic.s_medicine_id = Some(id);
                        }
                    }
                });
                if medicines.is_empty() {
                    shared_ui::components::caption(ui, "No medicines yet — add one first.");
                } else if let Some(selected_name) = &selected_name {
                    shared_ui::components::caption(ui, &format!("Selected: {selected_name}"));
                }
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
