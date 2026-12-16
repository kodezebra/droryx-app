//! Laboratory section inside the consultation workspace: lists
//! orders placed on this visit and orders new tests (type-ahead
//! chips, mirroring the prescription section).

use crate::app::NotesApp;
use crate::components::status::status_badge;
use crate::components::{field, section_card};
use app_core::domain::clinical::EncounterDetail;
use app_core::domain::laboratory::CreateLabOrderInput;
use uuid::Uuid;

impl NotesApp {
    pub(crate) fn labs_section(
        &mut self,
        ui: &mut egui::Ui,
        detail: &EncounterDetail,
        closed: bool,
    ) {
        let mut send = false;
        section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("Laboratory"));
            ui.add_space(6.0);
            let pending_views = self.clinic.lab_orders.clone();
            for order in &detail.lab_orders {
                ui.horizontal_wrapped(|ui| {
                    ui.label(&order.order_number);
                    status_badge(ui, &order.status);
                    if order.priority != "ROUTINE" {
                        ui.label(egui::RichText::new(&order.priority).strong());
                    }
                });
                if let Some(view) = pending_views.iter().find(|v| v.order.id == order.id) {
                    let names: Vec<String> = view
                        .items
                        .iter()
                        .map(|i| i.display_name_snapshot.clone())
                        .collect();
                    shared_ui::components::caption(ui, &names.join(", "));
                }
            }
            if detail.lab_orders.is_empty() {
                ui.label("No laboratory tests ordered for this visit yet.");
            }
            if closed {
                return;
            }
            ui.add_space(8.0);
            let picker_tests = self.clinic.lab_tests.clone();
            Self::lab_test_picker(
                ui,
                &picker_tests,
                &mut self.clinic.lab_c_search,
                &mut self.clinic.lab_c_test_ids,
            );
            ui.add_space(6.0);
            Self::lab_priority_picker(ui, &mut self.clinic.lab_c_priority);
            Self::lab_reason_pills(ui, &mut self.clinic.lab_c_reason);
            field(
                ui,
                "Reason (optional)",
                &mut self.clinic.lab_c_reason,
                "e.g. Fever, ?malaria",
                false,
            );
            if !self.clinic.lab_c_test_ids.is_empty() {
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if shared_ui::components::primary_button(ui, "Send order to Laboratory")
                        .clicked()
                    {
                        send = true;
                    }
                });
            }
        });
        if send {
            self.send_lab_order(detail.patient.id, detail.encounter.id);
        }
    }

    fn send_lab_order(&mut self, patient_id: Uuid, encounter_id: Uuid) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let input = CreateLabOrderInput {
            patient_id,
            encounter_id: Some(encounter_id),
            test_ids: std::mem::take(&mut self.clinic.lab_c_test_ids),
            priority: {
                let p = self.clinic.lab_c_priority.trim();
                if p.is_empty() {
                    None
                } else {
                    Some(p.to_string())
                }
            },
            reason: {
                let r = self.clinic.lab_c_reason.trim();
                if r.is_empty() {
                    None
                } else {
                    Some(r.to_string())
                }
            },
        };
        let key = Uuid::new_v4().to_string();
        match adapter.create_lab_order(&self.rt, input, Some(&key)) {
            Ok(order) => {
                self.clinic.lab_c_reason.clear();
                self.status = format!(
                    "Laboratory order {} sent. See the Laboratory workspace for samples and results.",
                    order.order_number
                );
                self.reload_encounter();
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Lab order failed: {message}"),
        }
    }
}
