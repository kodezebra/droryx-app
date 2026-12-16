//! Colored status/priority badges. One mapping for every domain
//! status string: the word carries the state, color reinforces it
//! (semantic palette roles only — warning amber, accent orange,
//! success green, danger red, muted grey).
//!
//! Status strings intentionally match on literals: several groups
//! share values (e.g. queue and encounter both use `IN_PROGRESS`),
//! and the badge meaning is the same for those shared values.

use shared_ui::palette::Palette;
use shared_ui::theme;

fn colors(ui: &egui::Ui) -> Palette {
    theme::current(ui.ctx())
}

/// Badge for a domain status string (queue, encounter, appointment,
/// clinical note, prescription, or invoice group).
/// Unknown values render muted with their raw text.
pub fn status_badge(ui: &mut egui::Ui, status: &str) {
    let p = colors(ui);
    let (label, color) = match status {
        "WAITING" => ("Waiting", p.warning),
        "CALLED" => ("Called", p.accent),
        "IN_PROGRESS" => ("In progress", p.accent),
        "COMPLETED" => ("Completed", p.success),
        "CLOSED" => ("Closed", p.text_muted),
        "CANCELLED" => ("Cancelled", p.text_muted),
        "NO_SHOW" => ("No-show", p.text_muted),
        "BOOKED" => ("Booked", p.text_muted),
        "CHECKED_IN" => ("Checked in", p.accent),
        "DRAFT" => ("Draft", p.text_muted),
        "SIGNED" => ("Signed", p.success),
        "PENDING" => ("Pending", p.warning),
        "PARTIALLY_DISPENSED" | "PARTIALLY_PAID" => ("Partial", p.accent),
        "DISPENSED" => ("Dispensed", p.success),
        "UNPAID" => ("Unpaid", p.danger),
        "PAID" => ("Paid", p.success),
        "ACTIVE" => ("Active", p.success),
        "ON_LEAVE" => ("On leave", p.warning),
        "INACTIVE" => ("Inactive", p.text_muted),
        other => (other, p.text_muted),
    };
    shared_ui::components::badge(ui, label, color);
}

/// Badge for a queue priority string.
pub fn priority_badge(ui: &mut egui::Ui, priority: &str) {
    let p = colors(ui);
    // Short labels: badges must fit their exact table columns.
    let (label, color) = match priority {
        "EMERGENCY" => ("Emerg.", p.danger),
        "URGENT" => ("Urgent", p.danger),
        "HIGH" => ("High", p.warning),
        "NORMAL" => ("Normal", p.text_muted),
        "LOW" => ("Low", p.text_muted),
        other => (other, p.text_muted),
    };
    shared_ui::components::badge(ui, label, color);
}
