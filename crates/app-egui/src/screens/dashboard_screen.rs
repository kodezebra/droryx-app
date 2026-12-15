use crate::app::{NotesApp, Screen};
use crate::components::empty_hint;

impl NotesApp {
    /// Shared guard: clinic screens need a live adapter.
    pub(crate) fn ensure_connected(&mut self, ui: &mut egui::Ui) -> bool {
        if self.adapter.is_some() {
            return true;
        }
        ui.heading("Not connected");
        ui.label("Choose the host computer to start pairing.");
        if shared_ui::components::primary_button(ui, "Open Network").clicked() {
            self.screen = Screen::Network;
        }
        false
    }

    pub fn show_dashboard(&mut self, ui: &mut egui::Ui) {
        if !self.ensure_connected(ui) {
            return;
        }
        crate::components::page(ui, 1080.0, |ui| {
            ui.heading("Today");
            ui.add_space(4.0);
            let Some(summary) = self.clinic.dashboard.clone() else {
                empty_hint(ui, "No clinic data yet. Register a patient to begin.");
                return;
            };
            ui.horizontal_wrapped(|ui| {
                shared_ui::components::stat_card(
                    ui,
                    "Waiting",
                    &summary.waiting_today.to_string(),
                    None,
                );
                shared_ui::components::stat_card(
                    ui,
                    "In consultation",
                    &summary.in_progress_today.to_string(),
                    None,
                );
                shared_ui::components::stat_card(
                    ui,
                    "Visits today",
                    &summary.encounters_today.to_string(),
                    None,
                );
                shared_ui::components::stat_card(
                    ui,
                    "Outstanding (UGX)",
                    &summary.outstanding_ugx.to_string(),
                    None,
                );
            });
            ui.add_space(16.0);
            ui.label(shared_ui::components::semibold("Needs attention").size(18.0));
            ui.add_space(8.0);
            let mut go: Option<Screen> = None;
            let mut row = |ui: &mut egui::Ui, label: String, target: Screen| {
                ui.horizontal(|ui| {
                    ui.label(label);
                    if shared_ui::components::secondary_compact(ui, "Open").clicked() {
                        go = Some(target);
                    }
                });
            };
            if summary.waiting_today > 0 {
                row(
                    ui,
                    format!("{} patient(s) waiting in the queue", summary.waiting_today),
                    Screen::Queue,
                );
                ui.add_space(4.0);
            }
            if summary.pending_prescriptions > 0 {
                row(
                    ui,
                    format!(
                        "{} prescription(s) awaiting dispensing",
                        summary.pending_prescriptions
                    ),
                    Screen::Pharmacy,
                );
                ui.add_space(4.0);
            }
            if summary.unpaid_invoices > 0 {
                row(
                    ui,
                    format!(
                        "{} unpaid invoice(s) — {} UGX outstanding",
                        summary.unpaid_invoices, summary.outstanding_ugx
                    ),
                    Screen::Billing,
                );
                ui.add_space(4.0);
            }
            if summary.expiring_batches_30d > 0 {
                row(
                    ui,
                    format!(
                        "{} stock batch(es) expire within 30 days",
                        summary.expiring_batches_30d
                    ),
                    Screen::Pharmacy,
                );
                ui.add_space(4.0);
            }
            if summary.low_stock_medicines > 0 {
                row(
                    ui,
                    format!(
                        "{} medicine(s) at low stock (5 or fewer)",
                        summary.low_stock_medicines
                    ),
                    Screen::Pharmacy,
                );
                ui.add_space(4.0);
            }
            if summary.waiting_today == 0
                && summary.pending_prescriptions == 0
                && summary.unpaid_invoices == 0
                && summary.expiring_batches_30d == 0
                && summary.low_stock_medicines == 0
            {
                empty_hint(ui, "Nothing needs attention right now.");
            }
            if let Some(screen) = go {
                self.screen = screen;
            }
        });
    }
}
