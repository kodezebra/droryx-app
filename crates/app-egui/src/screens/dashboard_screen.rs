use crate::app::{NotesApp, Screen};
use crate::components::{empty_hint, section_card};
use shared_ui::tokens::{RADII, SPACING, TYPE};

fn bento_kpi(
    ui: &mut egui::Ui,
    label: &str,
    value: &str,
    sub: &str,
    tint_soft: bool,
    palette: &shared_ui::palette::Palette,
) {
    let fill = if tint_soft {
        palette.accent_soft
    } else {
        palette.surface
    };
    let inner = (ui.available_width() - 2.0 * SPACING.lg - 2.0).max(0.0);
    egui::Frame::NONE
        .fill(fill.into())
        .stroke(egui::Stroke::new(1.0, palette.border))
        .corner_radius(egui::CornerRadius::same(RADII.md as u8))
        .inner_margin(egui::Margin::same(SPACING.lg as i8))
        .show(ui, |ui| {
            ui.set_width(inner);
            ui.set_min_height(78.0);
            ui.horizontal(|ui| {
                ui.label(
                    shared_ui::components::semibold(label)
                        .size(TYPE.small)
                        .color(palette.text_muted),
                );
                if tint_soft {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new("⚠")
                                .size(TYPE.small)
                                .color(palette.accent),
                        );
                    });
                }
            });
            ui.add_space(SPACING.xs);
            ui.add(
                egui::Label::new(shared_ui::components::semibold(value).size(TYPE.kpi)).truncate(),
            );
            ui.add_space(SPACING.xxs);
            ui.label(
                egui::RichText::new(sub)
                    .size(TYPE.small)
                    .color(palette.text_muted),
            );
        });
}

fn flow_bar(ui: &mut egui::Ui, label: &str, value: i64, max_val: i64, color: egui::Color32) {
    let palette = shared_ui::theme::current(ui.ctx());
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(label)
                .size(TYPE.small)
                .color(palette.text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(shared_ui::components::semibold(value.to_string()).size(TYPE.small));
        });
    });
    ui.add_space(3.0);
    let width = ui.available_width().max(20.0);
    let frac = if max_val > 0 {
        (value as f32 / max_val as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 7.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 4.0, palette.surface_alt);
    if frac > 0.0 {
        let fill_w = (rect.width() * frac).max(8.0);
        let fill_rect = egui::Rect::from_min_size(rect.min, egui::vec2(fill_w, rect.height()));
        ui.painter().rect_filled(fill_rect, 4.0, color);
    }
}

fn status_dot(ui: &mut egui::Ui, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.0, color);
}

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
            let palette = shared_ui::theme::current(ui.ctx());
            let Some(summary) = self.clinic.dashboard.clone() else {
                empty_hint(ui, "No clinic data yet. Register a patient to begin.");
                return;
            };
            let alerts_count = [
                summary.waiting_today > 0,
                summary.pending_prescriptions > 0,
                summary.pending_lab_orders > 0,
                summary.unpaid_invoices > 0,
                summary.expiring_batches_30d > 0,
                summary.low_stock_medicines > 0,
            ]
            .into_iter()
            .filter(|b| *b)
            .count();

            let mut go: Option<Screen> = None;
            let wide = ui.available_width() >= 820.0;

            let draw_flow = |ui: &mut egui::Ui| -> Option<Screen> {
                let mut target = None;
                section_card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(shared_ui::components::semibold("Today's flow").size(16.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if shared_ui::components::quiet_compact(ui, "Open queue").clicked() {
                                target = Some(Screen::Queue);
                            }
                        });
                    });
                    ui.add_space(SPACING.md);
                    let max_val = summary
                        .waiting_today
                        .max(summary.in_progress_today)
                        .max(summary.encounters_today)
                        .max(summary.pending_prescriptions)
                        .max(1);
                    flow_bar(
                        ui,
                        "Waiting in queue",
                        summary.waiting_today,
                        max_val,
                        palette.warning.into(),
                    );
                    ui.add_space(SPACING.sm);
                    flow_bar(
                        ui,
                        "In consultation",
                        summary.in_progress_today,
                        max_val,
                        palette.accent.into(),
                    );
                    ui.add_space(SPACING.sm);
                    flow_bar(
                        ui,
                        "Visits today",
                        summary.encounters_today,
                        max_val,
                        palette.success.into(),
                    );
                    ui.add_space(SPACING.sm);
                    flow_bar(
                        ui,
                        "Pending prescriptions",
                        summary.pending_prescriptions,
                        max_val,
                        palette.text_muted.into(),
                    );
                    ui.add_space(SPACING.sm);
                    flow_bar(
                        ui,
                        "Pending lab orders",
                        summary.pending_lab_orders,
                        max_val,
                        palette.warning.into(),
                    );
                    if summary.outstanding_ugx > 0 {
                        shared_ui::components::divider(ui);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Outstanding balance")
                                    .size(TYPE.small)
                                    .color(palette.text_muted),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        shared_ui::components::semibold(format!(
                                            "{} UGX",
                                            summary.outstanding_ugx
                                        ))
                                        .size(TYPE.small)
                                        .color(palette.danger),
                                    );
                                },
                            );
                        });
                    }
                });
                target
            };

            let draw_kpis = |ui: &mut egui::Ui| {
                ui.spacing_mut().item_spacing = egui::vec2(SPACING.md, SPACING.md);
                ui.columns(2, |cols| {
                    bento_kpi(
                        &mut cols[0],
                        "Waiting",
                        &summary.waiting_today.to_string(),
                        "In queue",
                        false,
                        &palette,
                    );
                    bento_kpi(
                        &mut cols[1],
                        "In consult",
                        &summary.in_progress_today.to_string(),
                        "Active",
                        false,
                        &palette,
                    );
                });
                ui.add_space(SPACING.md);
                ui.columns(2, |cols| {
                    bento_kpi(
                        &mut cols[0],
                        "Visits today",
                        &summary.encounters_today.to_string(),
                        "Encounters",
                        false,
                        &palette,
                    );
                    bento_kpi(
                        &mut cols[1],
                        "Alerts",
                        &alerts_count.to_string(),
                        if alerts_count > 0 {
                            "Need review"
                        } else {
                            "All clear"
                        },
                        alerts_count > 0,
                        &palette,
                    );
                });
            };

            // Top Bento Row.
            if wide {
                ui.spacing_mut().item_spacing.x = SPACING.md;
                let avail = ui.available_width();
                let left_w = (avail * 0.56).max(320.0);
                let right_w = (avail - left_w - SPACING.md).max(260.0);
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(left_w);
                        if let Some(s) = draw_flow(ui) {
                            go = Some(s);
                        }
                    });
                    ui.vertical(|ui| {
                        ui.set_width(right_w);
                        draw_kpis(ui);
                    });
                });
            } else {
                draw_kpis(ui);
                ui.add_space(SPACING.md);
                if let Some(s) = draw_flow(ui) {
                    go = Some(s);
                }
            }

            ui.add_space(SPACING.md);

            // Bottom Bento Row: Up Next + Recent Alerts feed.
            let queue_preview: Vec<_> = self.clinic.queue.iter().take(4).cloned().collect();
            let draw_up_next = |ui: &mut egui::Ui| -> Option<Screen> {
                let mut target = None;
                section_card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(shared_ui::components::semibold("Up next").size(16.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if shared_ui::components::quiet_compact(ui, "View all").clicked() {
                                target = Some(Screen::Queue);
                            }
                        });
                    });
                    ui.add_space(SPACING.sm);
                    if queue_preview.is_empty() {
                        empty_hint(ui, "No patients waiting in the queue.");
                    } else {
                        for (idx, view) in queue_preview.iter().enumerate() {
                            if idx > 0 {
                                shared_ui::components::divider(ui);
                            }
                            ui.horizontal(|ui| {
                                status_dot(ui, palette.accent.into());
                                ui.add_space(SPACING.xs);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&view.patient_name).strong(),
                                        )
                                        .truncate(),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} · {}",
                                            view.entry.priority, view.entry.status
                                        ))
                                        .size(TYPE.small)
                                        .color(palette.text_muted),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(
                                                view.entry.created_at.format("%H:%M").to_string(),
                                            )
                                            .size(TYPE.small)
                                            .color(palette.text_muted),
                                        );
                                    },
                                );
                            });
                        }
                    }
                });
                target
            };

            let draw_alerts = |ui: &mut egui::Ui| -> Option<Screen> {
                let mut nav = None;
                section_card(ui, |ui| {
                    ui.label(shared_ui::components::semibold("Needs attention").size(16.0));
                    ui.add_space(SPACING.sm);
                    let items: Vec<(shared_ui::tokens::Rgb, String, &str, Screen)> = [
                        (
                            summary.waiting_today > 0,
                            palette.warning,
                            format!("{} patient(s) waiting", summary.waiting_today),
                            "Ready for triage or consultation",
                            Screen::Queue,
                        ),
                        (
                            summary.pending_prescriptions > 0,
                            palette.warning,
                            format!("{} prescription(s) pending", summary.pending_prescriptions),
                            "Awaiting dispensing in Pharmacy",
                            Screen::Pharmacy,
                        ),
                        (
                            summary.pending_lab_orders > 0,
                            palette.warning,
                            format!("{} lab order(s) pending", summary.pending_lab_orders),
                            "Awaiting samples or results in Laboratory",
                            Screen::Laboratory,
                        ),
                        (
                            summary.unpaid_invoices > 0,
                            palette.danger,
                            format!("{} unpaid invoice(s)", summary.unpaid_invoices),
                            "Open Billing to record payment",
                            Screen::Billing,
                        ),
                        (
                            summary.expiring_batches_30d > 0,
                            palette.danger,
                            format!("{} batch(es) expiring soon", summary.expiring_batches_30d),
                            "Expires within 30 days",
                            Screen::Pharmacy,
                        ),
                        (
                            summary.low_stock_medicines > 0,
                            palette.warning,
                            format!("{} low-stock medicine(s)", summary.low_stock_medicines),
                            "5 or fewer units remaining",
                            Screen::Pharmacy,
                        ),
                    ]
                    .into_iter()
                    .filter_map(|(show, color, title, sub, target)| {
                        show.then_some((color, title, sub, target))
                    })
                    .collect();

                    if items.is_empty() {
                        empty_hint(ui, "Nothing needs attention right now.");
                    } else {
                        for (idx, (color, title, sub, target)) in items.into_iter().enumerate() {
                            if idx > 0 {
                                shared_ui::components::divider(ui);
                            }
                            ui.horizontal(|ui| {
                                status_dot(ui, color.into());
                                ui.add_space(SPACING.xs);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.label(egui::RichText::new(title).strong());
                                    ui.label(
                                        egui::RichText::new(sub)
                                            .size(TYPE.small)
                                            .color(palette.text_muted),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if shared_ui::components::secondary_compact(ui, "Open")
                                            .clicked()
                                        {
                                            nav = Some(target);
                                        }
                                    },
                                );
                            });
                        }
                    }
                });
                nav
            };

            if wide {
                ui.spacing_mut().item_spacing.x = SPACING.md;
                let avail = ui.available_width();
                let half = (avail - SPACING.md) / 2.0;
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(half);
                        if let Some(s) = draw_up_next(ui) {
                            go = Some(s);
                        }
                    });
                    ui.vertical(|ui| {
                        ui.set_width(half);
                        if let Some(s) = draw_alerts(ui) {
                            go = Some(s);
                        }
                    });
                });
            } else {
                if let Some(s) = draw_alerts(ui) {
                    go = Some(s);
                }
                ui.add_space(SPACING.md);
                if let Some(s) = draw_up_next(ui) {
                    go = Some(s);
                }
            }

            if let Some(screen) = go {
                self.screen = screen;
            }
        });
    }
}
