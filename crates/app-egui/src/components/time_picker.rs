//! Time field with a clock-icon popup (hour/minute combos + Now).
//! Typing stays the fast path (`9:30 AM` parses on the host); the
//! popup writes canonical 24-hour `HH:MM` as combos change.

use shared_ui::components as ui;
use shared_ui::icons::Icon;
use shared_ui::tokens::SPACING;

#[derive(Clone, Copy, Default)]
pub struct TimeFieldState {
    pub open: bool,
    pub hour: i64,
    pub minute: i64,
}

fn init_from(value: &str, state: &mut TimeFieldState) {
    if let Ok(canonical) = app_core::domain::dates::parse_time(value) {
        let parts: Vec<&str> = canonical.split(':').collect();
        if parts.len() == 2 {
            state.hour = parts[0].parse().unwrap_or(0);
            state.minute = parts[1].parse().unwrap_or(0);
            return;
        }
    }
    let now = chrono::Local::now();
    state.hour = now.format("%H").to_string().parse().unwrap_or(9);
    state.minute = (now.format("%M").to_string().parse::<i64>().unwrap_or(0) / 5) * 5;
}

/// Label-above time text field with a clock-icon popup button.
pub fn time_field(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut String,
    state: &mut TimeFieldState,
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
            let field_width = (ui.available_width() - 52.0).max(110.0);
            let resp = ui::text_field(ui, value, "HH:MM or 9:30 AM", field_width);
            captured = Some(resp);
            let btn = ui::icon_button(ui, Icon::CLOCK, 44.0).on_hover_text(if state.open {
                "Close time picker"
            } else {
                "Pick time"
            });
            anchor = Some(btn.rect);
            if btn.clicked() {
                if !state.open {
                    init_from(value, state);
                }
                state.open = !state.open;
            }
        });
        if state.open {
            if let Some(anchor_rect) = anchor {
                popup_time(ui, value, state, required, id_salt, anchor_rect);
            }
        }
    });
    captured.expect("time text field always rendered")
}

fn popup_time(
    ui: &mut egui::Ui,
    value: &mut String,
    state: &mut TimeFieldState,
    required: bool,
    id_salt: &str,
    anchor: egui::Rect,
) {
    let palette = shared_ui::theme::current(ui.ctx());
    let before = (state.hour, state.minute);
    let mut close = false;
    let mut clear = false;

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
                    ui.set_width(220.0);
                    ui.label(ui::semibold("Time"));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        hour_combo(ui, state);
                        ui.label(":");
                        minute_combo(ui, state);
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui::quiet_compact(ui, "Now").clicked() {
                            let now = chrono::Local::now();
                            state.hour = now.format("%H").to_string().parse().unwrap_or(9);
                            state.minute =
                                (now.format("%M").to_string().parse::<i64>().unwrap_or(0) / 5) * 5;
                        }
                        if !required && ui::quiet_compact(ui, "Clear").clicked() {
                            clear = true;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui::primary_compact(ui, "Done").clicked() {
                                close = true;
                            }
                        });
                    });
                });
        });

    // A combo (or Now) changed the state inside the popup: keep the
    // text field in sync with the canonical `HH:MM` value.
    if (state.hour, state.minute) != before {
        *value = format!("{:02}:{:02}", state.hour, state.minute);
    }
    if clear {
        value.clear();
        state.open = false;
    }
    if close {
        state.open = false;
    }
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

fn hour_combo(ui: &mut egui::Ui, state: &mut TimeFieldState) {
    egui::ComboBox::from_id_salt("time_hour")
        .selected_text(format!("{:02}", state.hour))
        .width(72.0)
        .show_ui(ui, |ui| {
            for hour in 0..24 {
                if ui
                    .selectable_label(state.hour == hour, format!("{hour:02}"))
                    .clicked()
                {
                    state.hour = hour;
                }
            }
        });
}

fn minute_combo(ui: &mut egui::Ui, state: &mut TimeFieldState) {
    egui::ComboBox::from_id_salt("time_minute")
        .selected_text(format!("{:02}", state.minute))
        .width(72.0)
        .show_ui(ui, |ui| {
            for minute in (0..60).step_by(5) {
                if ui
                    .selectable_label(state.minute == minute, format!("{minute:02}"))
                    .clicked()
                {
                    state.minute = minute;
                }
            }
        });
}
