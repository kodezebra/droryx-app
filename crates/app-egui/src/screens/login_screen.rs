//! Sign-in stage, borrowed from Stride's lock screen: brand at the
//! top, one elevated surface in the middle, quiet footer below.
//! Inside: pick your name on the left, then PIN pad or password on
//! the right. First-admin setup and forced credential change use
//! the same stage. Manual Lock returns here.

use crate::app::NotesApp;
use crate::components::page;
use crate::screens::login_widgets::{
    avatar, avatar_ink, avatar_tint, elevated_surface, notice, person_tile, pin_dots, pin_pad,
    stage_wash, wide_primary, AvatarColors, NoticeTone, PadInput,
};
use app_core::domain::users::{
    credential_kind_for_role, role_label, CreateUserInput, LoginResult, PublicUser,
    CREDENTIAL_PASSWORD, CREDENTIAL_PIN,
};
use shared_ui::icons::Icon;
use shared_ui::theme;
use shared_ui::tokens::{RADII, SPACING, TYPE};

const TILE_HEIGHT: f32 = 92.0;
const KEY_WIDTH: f32 = 64.0;
const KEY_HEIGHT: f32 = 52.0;
const PIN_MAX_DIGITS: usize = 8;
const PIN_MIN_DIGITS: usize = 4;

/// Labelled credential field styled exactly like the standard text
/// inputs (`secret_field`), with a web-style Show/Hide toggle beside
/// it. Visibility is per-field temp state keyed by label. Returns
/// the text field response (for Enter-to-submit detection).
pub(crate) fn credential_field(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut String,
    hint: &str,
) -> egui::Response {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = SPACING.xs;
        shared_ui::components::field_label(ui, label);
        let id = ui.id().with(("credential_visible", label));
        let mut visible: bool = ui.ctx().data(|data| data.get_temp(id)).unwrap_or(false);
        ui.horizontal(|ui| {
            let toggle_w = 72.0;
            let field_w = (ui.available_width() - toggle_w - SPACING.sm).max(80.0);
            let response = if visible {
                shared_ui::components::text_field(ui, value, hint, field_w)
            } else {
                shared_ui::components::secret_field(ui, value, hint, field_w)
            };
            if shared_ui::components::quiet_button(ui, if visible { "Hide" } else { "Show" })
                .clicked()
            {
                visible = !visible;
                ui.ctx().data_mut(|data| data.insert_temp(id, visible));
            }
            response
        })
        .inner
    })
    .inner
}

fn clean(message: &str) -> String {
    message
        .strip_prefix("validation: ")
        .unwrap_or(message)
        .to_string()
}

fn role_pill(ui: &mut egui::Ui, role: &str) {
    let palette = theme::current(ui.ctx());
    egui::Frame {
        inner_margin: egui::Margin {
            left: 8,
            right: 8,
            top: 3,
            bottom: 3,
        },
        fill: egui::Color32::from(palette.accent_soft),
        corner_radius: egui::CornerRadius::same(RADII.pill as u8),
        ..Default::default()
    }
    .show(ui, |ui| {
        ui.label(
            egui::RichText::new(role_label(role))
                .size(TYPE.small)
                .color(egui::Color32::from(palette.accent_ink())),
        );
    });
}

impl NotesApp {
    /// Centered stage column (Stride lock-screen proportions).
    fn login_stage<R>(
        ui: &mut egui::Ui,
        display_name: &str,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        stage_wash(ui);
        let wide = ui.available_width() >= 900.0;
        let width: f32 = if wide { 1040.0 } else { 560.0 };
        let width = width.min(ui.available_width() - SPACING.lg * 2.0);
        let height = if wide { 760.0 } else { 620.0 };
        let top = if wide {
            ((ui.available_height() - height) * 0.5).max(SPACING.sm)
        } else {
            SPACING.lg
        };
        ui.add_space(top);
        let mut result = None;
        ui.horizontal_top(|ui| {
            ui.add_space(((ui.available_width() - width) * 0.5).max(0.0));
            ui.vertical(|ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(shared_ui::components::semibold(display_name).size(TYPE.heading));
                        shared_ui::components::caption(ui, "Clinic desktop app");
                    });
                });
                ui.add_space(SPACING.xl);
                result = Some(elevated_surface(ui, if wide { 24 } else { 16 }, add));
            });
        });
        result.expect("stage content always runs")
    }

    pub fn show_login(&mut self, ui: &mut egui::Ui) {
        if self.auth_needs_setup.is_none() {
            if let Some(adapter) = self.adapter.clone() {
                match adapter.auth_status(&self.rt) {
                    Ok(status) => self.auth_needs_setup = Some(status.needs_setup),
                    Err(message) => {
                        self.login_error = clean(&message);
                        self.auth_needs_setup = Some(false);
                    }
                }
            }
        }
        let needs_setup = self.auth_needs_setup.unwrap_or(false);
        if !needs_setup && !self.login_users_tried {
            self.login_users_tried = true;
            if let Some(adapter) = self.adapter.clone() {
                match adapter.auth_users(&self.rt) {
                    Ok(users) => self.login_users = users,
                    Err(message) => self.login_error = clean(&message),
                }
            }
        }
        let display_name = self.config.lan.display_name.clone();
        Self::login_stage(ui, &display_name, |ui| {
            if needs_setup {
                self.setup_card(ui);
            } else {
                self.sign_in_card(ui);
            }
        });
        if !needs_setup {
            ui.add_space(SPACING.sm);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let palette = theme::current(ui.ctx());
                    ui.label(
                        egui::RichText::new("local only · no cloud")
                            .size(TYPE.small)
                            .color(egui::Color32::from(palette.text_muted)),
                    );
                });
            });
        }
    }

    fn setup_card(&mut self, ui: &mut egui::Ui) {
        ui.label(shared_ui::components::semibold("Set up this clinic").size(TYPE.kpi));
        ui.add_space(SPACING.xs);
        shared_ui::components::caption(
            ui,
            "No user accounts exist yet. Create the administrator account — \
             it is the way back in: it adds staff logins and can reset a \
             forgotten PIN or password. Use a password of at least 8 characters.",
        );
        ui.add_space(SPACING.md);
        crate::components::field(ui, "Username", &mut self.login_username, "e.g. owner", true);
        ui.add_space(SPACING.sm);
        credential_field(
            ui,
            "Password",
            &mut self.login_credential,
            "At least 8 characters",
        );
        if !self.login_error.trim().is_empty() {
            ui.add_space(SPACING.sm);
            notice(ui, &clean(&self.login_error), NoticeTone::Danger);
        }
        ui.add_space(SPACING.md);
        let ready =
            !self.login_username.trim().is_empty() && self.login_credential.trim().len() >= 8;
        if wide_primary(ui, "Create administrator", ready, 44.0).clicked() {
            self.do_bootstrap();
        }
    }

    fn sign_in_card(&mut self, ui: &mut egui::Ui) {
        let wide = ui.available_width() >= 760.0;
        let compact = !wide;
        let mut submit = false;
        if wide {
            ui.horizontal_top(|ui| {
                let left = (ui.available_width() * 0.56).max(320.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(left, ui.available_height()),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.set_width(left);
                        self.people_panel(ui, compact);
                    },
                );
                ui.add_space(SPACING.lg);
                ui.separator();
                ui.add_space(SPACING.lg);
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    submit = self.credential_panel(ui, compact);
                });
            });
        } else {
            self.people_panel(ui, compact);
            ui.add_space(SPACING.md);
            ui.separator();
            ui.add_space(SPACING.md);
            submit = self.credential_panel(ui, compact);
        }
        if submit {
            self.do_login();
        }
    }

    fn people_panel(&mut self, ui: &mut egui::Ui, compact: bool) {
        let palette = theme::current(ui.ctx());
        let dark = ui.visuals().dark_mode;
        ui.label(
            shared_ui::components::semibold("Who's working?").size(if compact {
                TYPE.heading
            } else {
                TYPE.kpi
            }),
        );
        ui.add_space(SPACING.xs);
        shared_ui::components::caption(ui, "Pick your name, then enter your PIN or password.");
        ui.add_space(SPACING.lg);

        let columns = if ui.available_width() >= 480.0 {
            3
        } else if ui.available_width() >= 300.0 {
            2
        } else {
            1
        };
        let gap = SPACING.sm;
        let tile_width = (ui.available_width() - gap * (columns - 1) as f32) / columns as f32;
        let mut drawn = 0usize;
        let mut pick: Option<String> = None;

        egui::Grid::new("droryx_login_people")
            .num_columns(columns)
            .spacing(egui::vec2(gap, gap))
            .show(ui, |ui| {
                for user in &self.login_users {
                    let selected = self.login_username == user.username;
                    let colors = if selected {
                        AvatarColors {
                            fill: palette.accent,
                            ink: palette.accent_text,
                        }
                    } else {
                        AvatarColors {
                            fill: avatar_tint(&user.display_name, dark),
                            ink: avatar_ink(dark, palette.text, palette.text),
                        }
                    };
                    let height = if compact { 64.0 } else { TILE_HEIGHT };
                    if person_tile(
                        ui,
                        &user.display_name,
                        &role_label(&user.role),
                        colors,
                        selected,
                        tile_width,
                        height,
                    )
                    .clicked()
                    {
                        pick = Some(user.username.clone());
                    }
                    drawn += 1;
                    if drawn % columns == 0 {
                        ui.end_row();
                    }
                }
            });
        if drawn == 0 {
            shared_ui::components::caption(
                ui,
                "No active users. Ask an administrator to create your login.",
            );
        }
        if let Some(username) = pick {
            self.login_username = username;
            self.login_credential.clear();
            self.login_error.clear();
        }
    }

    /// Returns true when the user submitted (button, Enter, or the
    /// 8th PIN digit — the gesture submits at max length).
    fn credential_panel(&mut self, ui: &mut egui::Ui, compact: bool) -> bool {
        let palette = theme::current(ui.ctx());
        let selected: Option<PublicUser> = self
            .login_users
            .iter()
            .find(|u| u.username == self.login_username)
            .cloned();
        let Some(user) = selected else {
            ui.add_space(48.0);
            ui.vertical_centered(|ui| {
                Icon::USER.paint_colored(ui, 40.0, egui::Color32::from(palette.border_strong));
                ui.add_space(SPACING.md);
                shared_ui::components::caption(ui, "Choose your name to continue.");
            });
            return false;
        };

        ui.horizontal(|ui| {
            avatar(
                ui,
                &user.display_name,
                56.0,
                AvatarColors {
                    fill: palette.accent,
                    ink: palette.accent_text,
                },
            );
            ui.add_space(SPACING.sm);
            ui.vertical(|ui| {
                ui.label(shared_ui::components::semibold(&user.display_name).size(TYPE.heading));
                role_pill(ui, &user.role);
            });
        });
        ui.add_space(SPACING.lg);

        if user.credential_kind == CREDENTIAL_PIN {
            self.pin_panel(ui, compact)
        } else {
            shared_ui::components::field_label(ui, "Password");
            let response =
                credential_field(ui, "Password", &mut self.login_credential, "Your password");
            let entered =
                response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            ui.add_space(SPACING.sm);
            self.login_notice(ui);
            ui.add_space(SPACING.md);
            let ready = !self.login_credential.is_empty();
            (wide_primary(ui, "Log in", ready, 44.0).clicked() || entered) && ready
        }
    }

    fn pin_panel(&mut self, ui: &mut egui::Ui, compact: bool) -> bool {
        let palette = theme::current(ui.ctx());
        // Keyboard digits land in the same string as the keypad.
        let mut typed = String::new();
        let mut backspace = false;
        ui.input(|input| {
            for event in &input.events {
                match event {
                    egui::Event::Text(text) => {
                        typed.extend(text.chars().filter(|ch| ch.is_ascii_digit()));
                    }
                    egui::Event::Key {
                        key: egui::Key::Backspace,
                        pressed: true,
                        ..
                    }
                    | egui::Event::Key {
                        key: egui::Key::Delete,
                        pressed: true,
                        ..
                    } => backspace = true,
                    _ => {}
                }
            }
        });
        let mut changed = false;
        for ch in typed.chars() {
            if self.login_credential.len() < PIN_MAX_DIGITS {
                self.login_credential.push(ch);
                changed = true;
            }
        }
        if backspace {
            self.login_credential.pop();
            changed = true;
        }
        if changed {
            self.login_error.clear();
        }

        ui.add_space(SPACING.xs);
        pin_dots(
            ui,
            self.login_credential.len(),
            PIN_MAX_DIGITS,
            palette.accent,
            palette.border_strong,
        );
        ui.add_space(SPACING.sm);
        self.login_notice(ui);
        ui.add_space(SPACING.md);

        let mut submit = false;
        if let Some(key) = pin_pad(ui, true, KEY_WIDTH, if compact { 44.0 } else { KEY_HEIGHT }) {
            match key {
                PadInput::Digit(ch) => {
                    if self.login_credential.len() < PIN_MAX_DIGITS {
                        self.login_credential.push(ch);
                    }
                }
                PadInput::Clear => self.login_credential.clear(),
                PadInput::Backspace => {
                    self.login_credential.pop();
                }
            }
            self.login_error.clear();
        }
        let ready = (PIN_MIN_DIGITS..=PIN_MAX_DIGITS).contains(&self.login_credential.len());
        ui.add_space(SPACING.md);
        if wide_primary(ui, "Log in", ready, 44.0).clicked() {
            submit = true;
        }
        // The 8th digit is the gesture; the button is the fallback.
        if self.login_credential.len() == PIN_MAX_DIGITS {
            submit = true;
        }
        submit
    }

    fn login_notice(&mut self, ui: &mut egui::Ui) {
        if !self.login_error.trim().is_empty() {
            notice(ui, &clean(&self.login_error), NoticeTone::Danger);
        }
    }

    pub fn show_change_credential(&mut self, ui: &mut egui::Ui) {
        let Some(user) = self.current_user.clone() else {
            return;
        };
        let is_password = credential_kind_for_role(&user.role) == CREDENTIAL_PASSWORD;
        page(ui, 560.0, |ui| {
            ui.add_space(24.0);
            elevated_surface(ui, 24, |ui| {
                ui.label(
                    shared_ui::components::semibold(if is_password {
                        "Set a new password"
                    } else {
                        "Set a new PIN"
                    })
                    .size(TYPE.heading),
                );
                ui.add_space(SPACING.xs);
                shared_ui::components::caption(
                    ui,
                    if is_password {
                        "An administrator reset your password. Enter the temporary one, \
                         then choose your own (at least 8 characters) to continue."
                    } else {
                        "An administrator reset your PIN. Enter the temporary PIN, \
                         then choose your own (4–8 digits) to continue."
                    },
                );
                ui.add_space(SPACING.md);
                credential_field(
                    ui,
                    "Temporary credential",
                    &mut self.change_current,
                    "Given to you by an administrator",
                );
                ui.add_space(SPACING.sm);
                credential_field(
                    ui,
                    if is_password {
                        "New password"
                    } else {
                        "New PIN"
                    },
                    &mut self.change_new,
                    if is_password {
                        "At least 8 characters"
                    } else {
                        "4–8 digits"
                    },
                );
                if !self.login_error.trim().is_empty() {
                    ui.add_space(SPACING.sm);
                    notice(ui, &clean(&self.login_error), NoticeTone::Danger);
                }
                ui.add_space(SPACING.md);
                let ready = !self.change_current.is_empty() && !self.change_new.is_empty();
                if wide_primary(ui, "Save and continue", ready, 44.0).clicked() {
                    self.do_change_credential();
                }
            });
        });
    }

    fn finish_login(&mut self, result: LoginResult) {
        let user = result.user.clone();
        if let Some(adapter) = self.adapter.clone() {
            self.adapter = Some(adapter.signed_in(&user, Some(result.token.clone())));
        }
        self.session_token = Some(result.token);
        self.current_user = Some(user.clone());
        self.login_credential.clear();
        self.change_current.clear();
        self.change_new.clear();
        self.login_error.clear();
        self.status = format!("Logged in as {}.", user.username);
        self.needs_refresh = true;
    }

    fn do_login(&mut self) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        match adapter.login(&self.rt, &self.login_username, &self.login_credential) {
            Ok(result) => self.finish_login(result),
            Err(message) => {
                self.login_error = clean(&message);
                self.login_credential.clear();
            }
        }
    }

    fn do_bootstrap(&mut self) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let input = CreateUserInput {
            staff_id: None,
            username: self.login_username.clone(),
            credential: self.login_credential.clone(),
            role: "ADMIN".to_string(),
        };
        match adapter.bootstrap_admin(&self.rt, input) {
            Ok(_) => match adapter.login(&self.rt, &self.login_username, &self.login_credential) {
                Ok(result) => self.finish_login(result),
                Err(message) => self.login_error = clean(&message),
            },
            Err(message) => self.login_error = clean(&message),
        }
    }

    fn do_change_credential(&mut self) {
        let (Some(adapter), Some(token)) = (self.adapter.clone(), self.session_token.clone())
        else {
            return;
        };
        match adapter.change_credential(&self.rt, &token, &self.change_current, &self.change_new) {
            Ok(updated) => {
                self.current_user = Some(updated);
                self.change_current.clear();
                self.change_new.clear();
                self.login_error.clear();
                self.status = "Credential updated.".to_string();
                self.needs_refresh = true;
            }
            Err(message) => self.login_error = clean(&message),
        }
    }

    /// Log out from the header avatar menu: ends the session
    /// server-side and returns to the sign-in stage.
    pub(crate) fn log_out_app(&mut self) {
        if let (Some(adapter), Some(token)) = (self.adapter.clone(), self.session_token.clone()) {
            let _ = adapter.logout(&self.rt, &token);
            self.adapter = Some(adapter.signed_out());
        }
        self.current_user = None;
        self.session_token = None;
        self.login_credential.clear();
        self.login_username.clear();
        self.login_users.clear();
        self.login_users_tried = false;
        self.change_current.clear();
        self.change_new.clear();
        self.login_error.clear();
        self.auth_needs_setup = None;
        self.clinic.payroll_preview = None;
        self.needs_refresh = false;
        self.status = "Logged out.".to_string();
    }
}
