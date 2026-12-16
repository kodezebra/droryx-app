use crate::app::{NotesApp, Phase, Screen};
use egui::RichText;
use shared_ui::icons::Icon;
use shared_ui::shell::{self, Sidebar};
use shared_ui::theme;
use shared_ui::tokens::{SPACING, TYPE};

impl NotesApp {
    fn role_badge(&self) -> &'static str {
        match self.phase {
            Phase::Picker => "[Setup]",
            Phase::Running if self.is_standalone => "[Standalone]",
            Phase::Running if self.is_host => "[Host]",
            Phase::Running => "[Client]",
        }
    }

    fn screen_title(&self) -> &'static str {
        match self.screen {
            Screen::Dashboard => "Overview",
            Screen::Patients => "Patients",
            Screen::Queue => "Appointments & Queue",
            Screen::Consultation => "Consultation",
            Screen::Pharmacy => "Pharmacy",
            Screen::Laboratory => "Laboratory",
            Screen::Billing => "Billing & Finance",
            Screen::Accounts => "Company Accounts",
            Screen::Staff => "Staff",
            Screen::Payroll => "Payroll",
            Screen::Users => "Users",
            Screen::Network => "Network",
            Screen::Settings => "Settings",
        }
    }

    /// Running chrome from shared-ui regions (status → sidebar → topbar →
    /// banner → workspace), the same order the showcase uses. Panels are
    /// claimed in call order from the root `Ui` (egui 0.36).
    pub(crate) fn show_shell(&mut self, ui: &mut egui::Ui) {
        let palette = theme::current(ui.ctx());

        shell::status(ui, |ui| {
            ui.label(
                RichText::new(&self.status)
                    .size(TYPE.status)
                    .color(palette.text_muted),
            );
            shell::status_end(ui, |ui| {
                shell::status_item(ui, Icon::USER, &self.device_name, palette.text_muted.into());
            });
        });

        // Local copy first: the closure needs `self` while the panel needs
        // `&mut open` (POS pattern); commit after the panel draws.
        let mut sidebar_open = self.sidebar_open;
        shell::sidebar(ui, Sidebar::default(), &mut sidebar_open, |ui| {
            ui.vertical(|ui| {
                ui.add_space(SPACING.xs);
                ui.label(shared_ui::components::semibold(&self.config.lan.display_name).size(19.0));
                ui.add_space(SPACING.xxs);
                ui.label(
                    RichText::new(format!(
                        "{}  v{}",
                        self.role_badge(),
                        env!("CARGO_PKG_VERSION")
                    ))
                    .size(TYPE.small)
                    .color(palette.text_muted),
                );
                ui.add_space(SPACING.xl);
                ui.label(
                    RichText::new("WORKSPACE")
                        .size(10.0)
                        .color(palette.text_muted)
                        .strong(),
                );
                ui.add_space(SPACING.sm);
                let role = self
                    .current_user
                    .as_ref()
                    .map(|u| u.role.clone())
                    .unwrap_or_default();
                let can = |screen: Screen| {
                    let area = match screen {
                        Screen::Patients => "patients",
                        Screen::Queue => "queue",
                        Screen::Consultation => "consultation",
                        Screen::Pharmacy => "pharmacy",
                        Screen::Laboratory => "laboratory",
                        Screen::Billing => "billing",
                        Screen::Accounts => "accounts",
                        Screen::Staff => "staff",
                        Screen::Payroll => "payroll",
                        Screen::Users => "users",
                        Screen::Dashboard | Screen::Network | Screen::Settings => return true,
                    };
                    app_core::domain::users::role_can(&role, area)
                };
                let nav = [
                    (Screen::Dashboard, Icon::DASHBOARD, "Overview"),
                    (Screen::Patients, Icon::USERS, "Patients"),
                    (Screen::Queue, Icon::NOTE, "Queue"),
                    (Screen::Consultation, Icon::USER, "Consultation"),
                    (Screen::Pharmacy, Icon::PACKAGE, "Pharmacy"),
                    (
                        Screen::Laboratory,
                        Icon::named("flask-conical").unwrap_or(Icon::CHART),
                        "Laboratory",
                    ),
                    (Screen::Billing, Icon::RECEIPT, "Billing & Finance"),
                    (
                        Screen::Accounts,
                        Icon::named("building-2").unwrap_or(Icon::CHART),
                        "Accounts",
                    ),
                    (
                        Screen::Staff,
                        Icon::named("users-round").unwrap_or(Icon::USER),
                        "Staff",
                    ),
                    (
                        Screen::Payroll,
                        Icon::named("wallet").unwrap_or(Icon::RECEIPT),
                        "Payroll",
                    ),
                    (
                        Screen::Users,
                        Icon::named("key-round").unwrap_or(Icon::USER),
                        "Users",
                    ),
                ];
                for (screen, icon, label) in nav {
                    if !can(screen) {
                        continue;
                    }
                    if shell::nav_item_icon(ui, self.screen == screen, icon, label).clicked() {
                        self.screen = screen;
                    }
                }
                if shell::nav_item_icon(
                    ui,
                    self.screen == Screen::Network,
                    Icon::NETWORK,
                    "Network",
                )
                .clicked()
                {
                    self.screen = Screen::Network;
                }
                if shell::nav_item_icon(
                    ui,
                    self.screen == Screen::Settings,
                    Icon::SETTINGS,
                    "Settings",
                )
                .clicked()
                {
                    self.screen = Screen::Settings;
                }
                let spare = (ui.available_height() - 62.0).max(8.0);
                ui.add_space(spare);
                let cta_w = ui.available_width();
                if can(Screen::Patients)
                    && ui
                        .add_sized(
                            [cta_w, 34.0],
                            egui::Button::new(
                                RichText::new("+ New Patient")
                                    .color(palette.accent_text)
                                    .strong(),
                            )
                            .fill(palette.accent)
                            .corner_radius(egui::CornerRadius::same(
                                shared_ui::tokens::RADII.sm as u8,
                            )),
                        )
                        .clicked()
                {
                    self.clinic.selected_patient = None;
                    self.screen = Screen::Patients;
                }
                ui.add_space(SPACING.xs);
                shared_ui::components::caption(ui, &self.device_name);
            });
        });
        self.sidebar_open = sidebar_open;

        egui::Panel::top("app_topbar")
            .exact_size(56.0)
            .frame(
                egui::Frame::new()
                    .fill(palette.surface.into())
                    .stroke(egui::Stroke::new(1.0, palette.border))
                    .inner_margin(egui::Margin::symmetric(SPACING.lg as i8, SPACING.sm as i8)),
            )
            .show(ui, |ui| {
                let mut logout = false;
                ui.horizontal_centered(|ui| {
                    ui.add_space(SPACING.xs);
                    ui.label(
                        shared_ui::components::semibold(self.screen_title())
                            .size(TYPE.heading)
                            .color(palette.text),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(user) = &self.current_user {
                            let display_name = user
                                .staff_id
                                .and_then(|id| {
                                    self.clinic
                                        .staff
                                        .iter()
                                        .find(|m| m.id == id)
                                        .map(|m| m.full_name.clone())
                                })
                                .unwrap_or_else(|| user.username.clone());
                            let response = crate::screens::login_widgets::avatar_button(
                                ui,
                                &display_name,
                                36.0,
                                crate::screens::login_widgets::AvatarColors {
                                    fill: palette.accent,
                                    ink: palette.accent_text,
                                },
                            );
                            egui::Popup::menu(&response).show(|ui| {
                                ui.set_width(220.0);
                                ui.label(shared_ui::components::semibold(&display_name));
                                shared_ui::components::caption(
                                    ui,
                                    &app_core::domain::users::role_label(&user.role),
                                );
                                ui.separator();
                                if ui.button("Log out").clicked() {
                                    logout = true;
                                    ui.close();
                                }
                            });
                        }
                    });
                });
                if logout {
                    self.log_out_app();
                }
            });

        self.show_banner(ui);

        shell::workspace(ui, |ui| match self.screen {
            Screen::Dashboard => self.show_dashboard(ui),
            Screen::Patients => self.show_patients(ui),
            Screen::Queue => self.show_queue(ui),
            Screen::Consultation => self.show_consultation(ui),
            Screen::Pharmacy => self.show_pharmacy(ui),
            Screen::Laboratory => self.show_laboratory(ui),
            Screen::Billing => self.show_billing(ui),
            Screen::Accounts => self.show_accounts(ui),
            Screen::Staff => self.show_staff(ui),
            Screen::Payroll => self.show_payroll(ui),
            Screen::Users => self.show_users(ui),
            Screen::Network => self.show_network(ui),
            Screen::Settings => self.show_settings(ui),
        });
    }
}
