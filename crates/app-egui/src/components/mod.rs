pub mod date_picker;
pub mod status;
pub mod table;
pub mod time_picker;

use app_core::domain::accounts::{AccountSummary, BillingAccount};
use shared_ui::components as ui;
use shared_ui::tokens::SPACING;
use uuid::Uuid;

/// Minimum available width for side-by-side table + detail panes.
/// Keeps the left worklist table wide enough that fixed + flex
/// columns never collapse or clip action buttons.
pub const PANE_BREAKPOINT: f32 = 1040.0;

/// A card whose width is determined by its container: it always
/// fills the container's inner width (same width for every card in
/// the same vertical stack), never sizes to its content. Use this
/// for every clinic section card instead of calling `shared_ui`'s
/// card directly, so widths stay uniform within a layout.
pub fn section_card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let inner = (ui.available_width() - 2.0 * SPACING.lg - 2.0).max(0.0);
    ui::card(ui, |ui| {
        ui.set_width(inner);
        add(ui)
    })
}

/// Compact toggleable chip used by inline type-ahead search results and
/// 1-click form presets (stride/clinic pattern — no floating popups).
pub fn chip_toggle(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
    let palette = shared_ui::theme::current(ui.ctx());
    let fill = if active {
        palette.accent_soft
    } else {
        palette.surface
    };
    let text_color = if active { palette.accent } else { palette.text };
    let stroke = if active {
        palette.accent
    } else {
        palette.border
    };
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .size(shared_ui::tokens::TYPE.small)
                .color(text_color),
        )
        .fill(fill)
        .stroke(egui::Stroke::new(1.0, stroke))
        .corner_radius(egui::CornerRadius::same(shared_ui::tokens::RADII.sm as u8)),
    )
    .clicked()
}

/// Calm inline anomaly pill (`danger` when severe, `warning` otherwise).
pub fn anomaly_pill(ui: &mut egui::Ui, label: &str, severe: bool) {
    let palette = shared_ui::theme::current(ui.ctx());
    let color = if severe {
        palette.danger
    } else {
        palette.warning
    };
    shared_ui::components::badge(ui, label, color);
}

/// Responsive filter/search input filling available width up to `max_width`.
pub fn filter_field(
    ui: &mut egui::Ui,
    value: &mut String,
    hint: &str,
    max_width: f32,
) -> egui::Response {
    let width = ui.available_width().min(max_width).max(120.0);
    ui::text_field(ui, value, hint, width)
}

/// Constrain content to a left-aligned column of at most `max_width`
/// inside its container (form fields and reading text never stretch
/// to the full card/pane width on wide windows). The column is as
/// wide as the container when the container is narrower.
pub fn form_column<R>(
    ui: &mut egui::Ui,
    max_width: f32,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let width = max_width.min(ui.available_width());
    ui.vertical(|ui| {
        ui.set_width(width);
        add(ui)
    })
    .inner
}

/// Legacy horizontal label+field (Network screen compact rows).
/// New clinic forms use [`field`] (label above) instead.
pub fn label_row(ui: &mut egui::Ui, label: &str, value: &mut String) -> egui::Response {
    ui.horizontal(|ui| {
        ui::field_label(ui, label);
        ui::text_field(ui, value, "", 220.0)
    })
    .inner
}

pub fn empty_hint(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).color(ui.visuals().weak_text_color()));
}

/// Label-above stacked field filling its column width.
/// Required fields get a `*` marker; callers add an `inline_error`
/// under the field when validation fails (never the distant status bar).
pub fn field(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut String,
    hint: &str,
    required: bool,
) -> egui::Response {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = SPACING.xs;
        ui.horizontal(|ui| {
            ui::field_label(ui, label);
            if required {
                let accent: egui::Color32 = shared_ui::theme::current(ui.ctx()).accent.into();
                ui.label(egui::RichText::new("*").color(accent).strong());
            }
        });
        let width = ui.available_width();
        ui::text_field(ui, value, hint, width)
    })
    .inner
}

/// Label-above combo box for closed vocabularies (sex, blood group,
/// payment method, priority) — never free-typed enums.
pub fn combo_field(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut String,
    options: &[&str],
    id_salt: &str,
) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = SPACING.xs;
        ui::field_label(ui, label);
        egui::ComboBox::from_id_salt(id_salt)
            .selected_text(if value.is_empty() {
                "Choose…"
            } else {
                value.as_str()
            })
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for option in options {
                    if ui.selectable_label(value == *option, *option).clicked() {
                        *value = (*option).to_string();
                    }
                }
            });
    });
}

pub fn billing_account_label(account: &BillingAccount) -> String {
    if account.active {
        format!("{} · {}", account.account_number, account.name)
    } else {
        format!("{} · {} (inactive)", account.account_number, account.name)
    }
}

/// Company-account dropdown over a dynamic account list. Selection
/// is stored as the account id (`None` = bill the patient directly).
pub fn account_field(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut Option<Uuid>,
    accounts: &[AccountSummary],
    id_salt: &str,
) {
    let selected_text = match value {
        Some(id) => accounts
            .iter()
            .find(|a| a.account.id == *id)
            .map(|a| billing_account_label(&a.account))
            .unwrap_or_else(|| "Choose…".to_string()),
        None => "No company".to_string(),
    };
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = SPACING.xs;
        ui::field_label(ui, label);
        egui::ComboBox::from_id_salt(id_salt)
            .selected_text(selected_text)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                if ui.selectable_label(value.is_none(), "No company").clicked() {
                    *value = None;
                }
                for summary in accounts {
                    let account_label = billing_account_label(&summary.account);
                    if ui
                        .selectable_label(*value == Some(summary.account.id), account_label)
                        .clicked()
                    {
                        *value = Some(summary.account.id);
                    }
                }
            });
    });
}

/// Two-column form grid with comfortable gutters: the closure gets
/// both column `Ui`s (fields inside stack label-above at column width).
pub fn form_grid_2<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut [egui::Ui]) -> R) -> R {
    ui.spacing_mut().item_spacing.x = SPACING.md;
    ui.columns(2, add)
}

/// Centered page column capped at `max_width` (forms/readable text
/// never stretch edge-to-edge on wide monitors).
pub fn page<R>(ui: &mut egui::Ui, max_width: f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let avail = ui.available_width();
    let width = max_width.min(avail);
    let side = ((avail - width) / 2.0).max(0.0);
    ui.horizontal(|ui| {
        ui.add_space(side);
        ui.vertical(|ui| {
            ui.set_width(width);
            add(ui)
        })
        .inner
    })
    .inner
}

/// Master–detail pane widths for a two-pane screen: the left pane
/// gets `wish` points clamped to 55% of available (240pt floor) so
/// the pair never overflows horizontally. Screens build the actual
/// `StripBuilder` inline (one closure owning `&mut self`, cells
/// borrowing it sequentially).
pub fn pane_left_width(available: f32, wish: f32) -> f32 {
    wish.min((available * 0.55).max(240.0))
}

/// Whether there is room for a side-by-side pane layout.
pub fn wide_enough(ui: &egui::Ui, min_width: f32) -> bool {
    ui.available_width() >= min_width
}
