//! Shared data-table configuration.
//!
//! One wrapper so every worklist table gets the same comfortable
//! geometry: generous cell margins (buttons never sit on the cell
//! edge), 44pt rows (a 32pt compact button gets 6pt clear above and
//! below), striped rows, sticky header, vertical-only scrolling.
//! Column widths are the caller's job: exact widths for numbers,
//! dates, statuses and actions; `Column::remainder` for the flexible
//! text column — the table always fits the available width and never
//! needs horizontal scrolling.

use egui_extras::{Column, TableBuilder};
use shared_ui::tokens::TYPE;

pub const ROW_HEIGHT: f32 = 44.0;
pub const HEADER_HEIGHT: f32 = 34.0;

/// Wrap cell content with comfortable padding (12pt sides, 6pt
/// top/bottom) so buttons never sit squeezed against the cell edge.
/// egui 0.36 tables have no cell-margin setting, so padding is
/// explicit per cell — use this around every cell's content.
pub fn cell_pad<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(12, 6))
        .show(ui, add)
        .inner
}

pub fn data_table(ui: &mut egui::Ui) -> TableBuilder<'_> {
    TableBuilder::new(ui)
        .striped(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .auto_shrink([false, false])
        .max_scroll_height(f32::INFINITY)
}

/// Column helpers (exact = fixed, remainder = takes what's left).
pub fn fixed(width: f32) -> Column {
    Column::exact(width)
}

pub fn flex() -> Column {
    Column::remainder()
}

/// Muted small header label.
pub fn header_label(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .size(TYPE.small)
            .color(ui.visuals().weak_text_color())
            .strong(),
    );
}

/// Right-aligned muted small header label for numeric columns.
pub fn header_label_right(ui: &mut egui::Ui, text: &str) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        header_label(ui, text);
    });
}

/// Single-line truncated cell with hover tooltip revealing full text.
pub fn text_cell(ui: &mut egui::Ui, text: &str, strong: bool) {
    let mut rt = egui::RichText::new(text);
    if strong {
        rt = rt.strong();
    }
    let resp = ui.add(egui::Label::new(rt).truncate());
    if !text.is_empty() {
        resp.on_hover_text(text);
    }
}

/// Clickable primary-identifier cell (hybrid pattern: selects the row
/// context without full-row click stealing inline action buttons).
pub fn link_cell(ui: &mut egui::Ui, text: &str, selected: bool, tooltip: &str) -> bool {
    let rt = egui::RichText::new(text).strong();
    let btn = egui::Button::selectable(selected, rt).truncate();
    ui.add(btn).on_hover_text(tooltip).clicked()
}

/// Compact table card toolbar: title + count on left, filter on right.
pub fn table_toolbar(ui: &mut egui::Ui, title: &str, filter: &mut String, hint: &str) {
    ui.horizontal(|ui| {
        ui.label(shared_ui::components::semibold(title).size(16.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            crate::components::filter_field(ui, filter, hint, 260.0);
        });
    });
    ui.add_space(shared_ui::tokens::SPACING.sm);
}

/// Empty-state hint when a search filter matches no rows.
pub fn table_empty(ui: &mut egui::Ui, text: &str) {
    ui.add_space(6.0);
    ui.label(egui::RichText::new(text).color(ui.visuals().weak_text_color()));
}

/// Right-aligned numeric cell.
pub fn number_cell(ui: &mut egui::Ui, text: &str) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.add(egui::Label::new(text).truncate());
    });
}

/// Right-aligned numeric cell tinted with a semantic color (e.g. low stock).
pub fn number_cell_colored(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.add(egui::Label::new(egui::RichText::new(text).color(color).strong()).truncate());
    });
}
