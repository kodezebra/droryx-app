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
pub const HEADER_HEIGHT: f32 = 32.0;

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

/// Right-aligned numeric cell.
pub fn number_cell(ui: &mut egui::Ui, text: &str) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.label(text);
    });
}
