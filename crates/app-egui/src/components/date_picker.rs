//! Date field with a small calendar popup. Typing stays the fast
//! path (the host parser accepts many shapes — see
//! `app_core::domain::dates`); the picker is for pointer users and
//! for confirming the canonical day. State lives in the caller
//! (`DateFieldState` per field in `ClinicUi`).

use chrono::{Datelike, NaiveDate};
use shared_ui::components as ui;
use shared_ui::tokens::SPACING;

#[derive(Clone, Copy, Default)]
pub struct DateFieldState {
    pub open: bool,
    pub view_year: i32,
    pub view_month: u32,
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Monday-first calendar cells for one month (`None` = blank pad).
pub fn month_cells(year: i32, month: u32) -> Vec<Option<u32>> {
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap_or_default();
    let blanks = first.weekday().num_days_from_monday() as usize;
    let mut cells: Vec<Option<u32>> = vec![None; blanks];
    cells.extend((1..=days_in_month(year, month)).map(Some));
    cells
}

fn shift_month(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let total = year * 12 + (month as i32 - 1) + delta;
    let y = total.div_euclid(12);
    let m = total.rem_euclid(12) as u32 + 1;
    (y, m)
}

/// Label-above date text field with a "Pick date" calendar button.
/// The text stays freely editable (host normalizes on save).
pub fn date_field(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut String,
    state: &mut DateFieldState,
    required: bool,
    id_salt: &str,
) -> egui::Response {
    let mut captured: Option<egui::Response> = None;
    let mut anchor: Option<egui::Rect> = None;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = SPACING.xs;
        ui.horizontal(|ui| {
            ui::field_label(ui, label);
            if required {
                let accent: egui::Color32 = shared_ui::theme::current(ui.ctx()).accent.into();
                ui.label(egui::RichText::new("*").color(accent).strong());
            }
        });
        ui.horizontal(|ui| {
            let field_width = (ui.available_width() - 52.0).max(120.0);
            let resp = ui::text_field(ui, value, "YYYY-MM-DD or 15/12/2026", field_width);
            captured = Some(resp);
            let btn = ui::icon_button(ui, shared_ui::icons::Icon::CALENDAR, 44.0).on_hover_text(
                if state.open {
                    "Close calendar"
                } else {
                    "Pick date"
                },
            );
            anchor = Some(btn.rect);
            if btn.clicked() {
                if !state.open {
                    let base = app_core::domain::dates::parse_date(value)
                        .unwrap_or_else(|_| chrono::Local::now().date_naive());
                    state.view_year = base.year();
                    state.view_month = base.month();
                }
                state.open = !state.open;
            }
        });
        if state.open {
            if let Some(anchor_rect) = anchor {
                popup_calendar(ui, value, state, required, id_salt, anchor_rect);
            }
        }
    });
    captured.expect("date text field always rendered")
}

fn popup_calendar(
    ui: &mut egui::Ui,
    value: &mut String,
    state: &mut DateFieldState,
    required: bool,
    id_salt: &str,
    anchor: egui::Rect,
) {
    let palette = shared_ui::theme::current(ui.ctx());
    let selected = app_core::domain::dates::parse_date(value).ok();
    let mut picked: Option<NaiveDate> = None;
    let mut clear = false;
    let mut close = false;

    let area = egui::Area::new(egui::Id::new(id_salt))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(anchor.left(), anchor.bottom() + 6.0))
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(palette.surface.into())
                .stroke(egui::Stroke::new(
                    1.0,
                    egui::Color32::from(palette.border_strong),
                ))
                .corner_radius(shared_ui::tokens::RADII.md as u8)
                .inner_margin(egui::Margin::same(SPACING.md as i8))
                .show(ui, |ui| {
                    ui.set_width(244.0);
                    // Month header with prev/next.
                    ui.horizontal(|ui| {
                        if ui::quiet_compact(ui, "‹").clicked() {
                            (state.view_year, state.view_month) =
                                shift_month(state.view_year, state.view_month, -1);
                        }
                        let title = NaiveDate::from_ymd_opt(state.view_year, state.view_month, 1)
                            .map(|d| d.format("%B %Y").to_string())
                            .unwrap_or_default();
                        ui.label(ui::semibold(title));
                        if ui::quiet_compact(ui, "›").clicked() {
                            (state.view_year, state.view_month) =
                                shift_month(state.view_year, state.view_month, 1);
                        }
                    });
                    ui.add_space(6.0);
                    // Weekday header (Monday first).
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for day in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
                            ui.allocate_ui(egui::vec2(30.0, 18.0), |ui| {
                                ui.label(
                                    egui::RichText::new(day)
                                        .small()
                                        .color(ui.visuals().weak_text_color()),
                                );
                            });
                        }
                    });
                    ui.add_space(2.0);
                    // Day grid.
                    let cells = month_cells(state.view_year, state.view_month);
                    for week in cells.chunks(7) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            for cell in week {
                                match cell {
                                    Some(day) => {
                                        let date = NaiveDate::from_ymd_opt(
                                            state.view_year,
                                            state.view_month,
                                            *day,
                                        );
                                        let is_selected = date.is_some() && date == selected;
                                        let accent: egui::Color32 = palette.accent.into();
                                        let text = if is_selected {
                                            egui::RichText::new(day.to_string())
                                                .color(accent)
                                                .strong()
                                        } else {
                                            egui::RichText::new(day.to_string())
                                        };
                                        if ui
                                            .add_sized([30.0, 28.0], egui::Button::new(text))
                                            .clicked()
                                        {
                                            picked = date;
                                        }
                                    }
                                    None => {
                                        ui.allocate_space(egui::vec2(30.0, 28.0));
                                    }
                                }
                            }
                        });
                        ui.add_space(2.0);
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui::quiet_compact(ui, "Today").clicked() {
                            picked = Some(chrono::Local::now().date_naive());
                        }
                        if !required && ui::quiet_compact(ui, "Clear").clicked() {
                            clear = true;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui::quiet_compact(ui, "Close").clicked() {
                                close = true;
                            }
                        });
                    });
                });
        });

    if let Some(date) = picked {
        *value = date.format("%Y-%m-%d").to_string();
        state.open = false;
    }
    if clear {
        value.clear();
        state.open = false;
    }
    if close {
        state.open = false;
    }
    // Click outside (popup and anchor) closes.
    let popup_rect = area.response.rect;
    let clicked_outside = ui.input(|i| {
        i.pointer
            .primary_clicked()
            .then(|| i.pointer.latest_pos())
            .flatten()
            .is_some_and(|pos| !popup_rect.contains(pos) && !anchor.contains(pos))
    });
    if clicked_outside {
        state.open = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn month_cells_monday_first() {
        // Feb 2026 starts on a Sunday -> 6 blanks, 28 days (not leap).
        let feb = month_cells(2026, 2);
        assert_eq!(feb.iter().take_while(|c| c.is_none()).count(), 6);
        assert_eq!(feb.iter().filter(|c| c.is_some()).count(), 28);
        // Feb 2024 is a leap year.
        let feb24 = month_cells(2024, 2);
        assert_eq!(feb24.iter().filter(|c| c.is_some()).count(), 29);
        // Dec 2026 starts on a Tuesday -> 1 blank.
        let dec = month_cells(2026, 12);
        assert_eq!(dec[0], None);
        assert_eq!(dec[1], Some(1));
    }

    #[test]
    fn month_shift_wraps_years() {
        assert_eq!(shift_month(2026, 1, -1), (2025, 12));
        assert_eq!(shift_month(2026, 12, 1), (2027, 1));
    }
}
