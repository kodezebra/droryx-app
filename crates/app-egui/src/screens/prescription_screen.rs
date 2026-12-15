use crate::app::NotesApp;
use crate::components::status::status_badge;
use crate::components::{anomaly_pill, chip_toggle, field, form_grid_2};
use crate::screens::clinical_catalog::{
    allergy_overlap, common_for_medicine, dose_prefill, medicine_search_matches, RX_DURATIONS,
    RX_FREQUENCIES, RX_ROUTES,
};
use app_core::domain::pharmacy::{CreatePrescriptionInput, PrescriptionItemInput};
use shared_ui::tokens::SPACING;

impl NotesApp {
    pub(crate) fn prescription_section(
        &mut self,
        ui: &mut egui::Ui,
        detail: &app_core::domain::clinical::EncounterDetail,
        closed: bool,
    ) {
        crate::components::section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Prescriptions"));
            ui.add_space(6.0);
            for rx in &detail.prescriptions {
                ui.horizontal(|ui| {
                    ui.label(&rx.prescription_number);
                    status_badge(ui, &rx.status);
                });
            }
            if detail.prescriptions.is_empty() {
                ui.label("No prescriptions for this visit yet.");
            }
            if closed {
                return;
            }
            ui.add_space(8.0);
            // Medicine type-ahead (stride/clinic inline-chip pattern).
            let medicines = self.clinic.medicines.clone();
            let selected_stock = self
                .clinic
                .rx_medicine_id
                .and_then(|id| medicines.iter().find(|m| m.medicine.id == id));
            let selected_name = selected_stock
                .map(|m| m.medicine.name.clone())
                .unwrap_or_else(|| "None selected".to_string());
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = SPACING.xs;
                field(
                    ui,
                    "Search medicine",
                    &mut self.clinic.rx_search,
                    "Type name, code or generic…",
                    true,
                );
                let needle = self.clinic.rx_search.trim().to_lowercase();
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
                        let active = self.clinic.rx_medicine_id == Some(id);
                        let label =
                            format!("{} ({})", stock.medicine.name, stock.quantity_remaining);
                        if chip_toggle(ui, &label, active) {
                            self.clinic.rx_medicine_id = Some(id);
                            self.clinic.rx_dose = dose_prefill(
                                &self.clinic.rx_dose,
                                stock.medicine.strength.as_deref(),
                            );
                        }
                    }
                });
                if selected_stock.is_some() {
                    shared_ui::components::caption(ui, &format!("Selected: {selected_name}"));
                }
            });
            // Informational allergy overlap safety nudge.
            if let Some(stock) = selected_stock {
                let generic_with_class = {
                    let generic = stock.medicine.generic_name.as_deref().unwrap_or("");
                    match common_for_medicine(
                        &stock.medicine.name,
                        stock.medicine.generic_name.as_deref(),
                        &stock.medicine.code,
                    ) {
                        Some(common) => format!("{generic} {}", common.drug_class),
                        None => generic.to_string(),
                    }
                };
                if let Some(matched) = allergy_overlap(
                    detail.patient.allergies.as_deref(),
                    &stock.medicine.name,
                    Some(&generic_with_class),
                ) {
                    ui.add_space(6.0);
                    anomaly_pill(ui, &format!("⚠ Possible allergy match: {matched}"), true);
                }
            }
            ui.add_space(10.0);
            form_grid_2(ui, |cols| {
                field(
                    &mut cols[0],
                    "Dose",
                    &mut self.clinic.rx_dose,
                    "e.g. 500mg",
                    true,
                );
                field(
                    &mut cols[0],
                    "Route",
                    &mut self.clinic.rx_route,
                    "e.g. PO",
                    true,
                );
                cols[0].horizontal_wrapped(|ui| {
                    for route in RX_ROUTES {
                        let active = self.clinic.rx_route.eq_ignore_ascii_case(route);
                        if chip_toggle(ui, route, active) {
                            self.clinic.rx_route = (*route).to_string();
                        }
                    }
                });
                field(
                    &mut cols[0],
                    "Quantity",
                    &mut self.clinic.rx_qty,
                    "Whole units",
                    true,
                );
                field(
                    &mut cols[1],
                    "Frequency",
                    &mut self.clinic.rx_frequency,
                    "e.g. BD",
                    true,
                );
                cols[1].horizontal_wrapped(|ui| {
                    for freq in RX_FREQUENCIES {
                        let active = self.clinic.rx_frequency.eq_ignore_ascii_case(freq);
                        if chip_toggle(ui, freq, active) {
                            self.clinic.rx_frequency = (*freq).to_string();
                        }
                    }
                });
                field(
                    &mut cols[1],
                    "Duration",
                    &mut self.clinic.rx_duration,
                    "e.g. 5 days",
                    true,
                );
                cols[1].horizontal_wrapped(|ui| {
                    for dur in RX_DURATIONS {
                        let active = self.clinic.rx_duration.eq_ignore_ascii_case(dur);
                        if chip_toggle(ui, dur, active) {
                            self.clinic.rx_duration = (*dur).to_string();
                        }
                    }
                });
            });
            ui.add_space(10.0);
            field(
                ui,
                "Instructions",
                &mut self.clinic.rx_instructions,
                "Optional — e.g. Take after food",
                false,
            );
            ui.add_space(12.0);
            if shared_ui::components::secondary_button(ui, "Add item").clicked() {
                self.add_rx_item();
            }
            let mut remove: Option<usize> = None;
            for (index, item) in self.clinic.rx_items.iter().enumerate() {
                let name = medicines
                    .iter()
                    .find(|m| m.medicine.id == item.medicine_id)
                    .map(|m| m.medicine.name.clone())
                    .unwrap_or_else(|| "Medicine".to_string());
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "{name} — {} {} {} {} x{}",
                        item.dose, item.route, item.frequency, item.duration, item.quantity
                    ));
                    if shared_ui::components::quiet_compact(ui, "Remove").clicked() {
                        remove = Some(index);
                    }
                });
            }
            if let Some(index) = remove {
                self.clinic.rx_items.remove(index);
            }
            if !self.clinic.rx_items.is_empty() {
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if shared_ui::components::primary_button(ui, "Send prescription to pharmacy")
                        .clicked()
                    {
                        self.send_prescription();
                    }
                });
            }
        });
    }

    fn add_rx_item(&mut self) {
        let Some(medicine_id) = self.clinic.rx_medicine_id else {
            self.status = "Choose a medicine first.".into();
            return;
        };
        let Ok(quantity) = self.clinic.rx_qty.trim().parse::<i64>() else {
            self.status = "Quantity must be a whole number.".into();
            return;
        };
        self.clinic.rx_items.push(PrescriptionItemInput {
            medicine_id,
            dose: self.clinic.rx_dose.clone(),
            route: self.clinic.rx_route.clone(),
            frequency: self.clinic.rx_frequency.clone(),
            duration: self.clinic.rx_duration.clone(),
            quantity,
            instructions: {
                let text = self.clinic.rx_instructions.trim();
                if text.is_empty() {
                    None
                } else {
                    Some(text.to_string())
                }
            },
        });
        self.clinic.rx_dose.clear();
        self.clinic.rx_qty.clear();
        self.clinic.rx_instructions.clear();
    }

    fn send_prescription(&mut self) {
        let (Some(adapter), Some(encounter_id)) =
            (self.adapter.clone(), self.clinic.selected_encounter_id)
        else {
            return;
        };
        let input = CreatePrescriptionInput {
            items: std::mem::take(&mut self.clinic.rx_items),
        };
        match adapter.create_prescription(&self.rt, encounter_id, input) {
            Ok(rx) => {
                self.status = format!("Prescription {} sent to pharmacy.", rx.prescription_number);
                self.reload_encounter();
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Prescription failed: {message}"),
        }
    }
}
