//! Sign-in gate: first-admin setup when no users exist, otherwise
//! username + PIN/password. Manual Lock returns here; a forced
//! credential change (after an admin reset) blocks the shell
//! until the user sets their own.

use crate::app::NotesApp;
use crate::components::page;
use app_core::domain::users::{
    credential_kind_for_role, CreateUserInput, LoginResult, CREDENTIAL_PASSWORD,
};

/// Labelled credential field styled exactly like the standard text
/// inputs (`secret_field`), with a web-style Show/Hide toggle beside
/// it. Visibility is per-field temp state keyed by label.
pub(crate) fn credential_field(ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = shared_ui::tokens::SPACING.xs;
        shared_ui::components::field_label(ui, label);
        let id = ui.id().with(("credential_visible", label));
        let mut visible: bool = ui.ctx().data(|data| data.get_temp(id)).unwrap_or(false);
        ui.horizontal(|ui| {
            let toggle_w = 72.0;
            let field_w =
                (ui.available_width() - toggle_w - shared_ui::tokens::SPACING.sm).max(80.0);
            if visible {
                shared_ui::components::text_field(ui, value, hint, field_w);
            } else {
                shared_ui::components::secret_field(ui, value, hint, field_w);
            }
            if shared_ui::components::quiet_button(ui, if visible { "Hide" } else { "Show" })
                .clicked()
            {
                visible = !visible;
                ui.ctx().data_mut(|data| data.insert_temp(id, visible));
            }
        });
    });
}

fn clean(message: &str) -> String {
    message
        .strip_prefix("validation: ")
        .unwrap_or(message)
        .to_string()
}

impl NotesApp {
    fn error_label(&self, ui: &mut egui::Ui) {
        if !self.login_error.trim().is_empty() {
            let palette = shared_ui::theme::current(ui.ctx());
            ui.label(egui::RichText::new(clean(&self.login_error)).color(palette.danger));
            ui.add_space(6.0);
        }
    }

    pub fn show_login(&mut self, ui: &mut egui::Ui) {
        if self.auth_needs_setup.is_none() {
            if let Some(adapter) = self.adapter.clone() {
                match adapter.auth_status(&self.rt) {
                    Ok(status) => self.auth_needs_setup = Some(status.needs_setup),
                    Err(message) => {
                        self.login_error = message;
                        self.auth_needs_setup = Some(false);
                    }
                }
            }
        }
        let needs_setup = self.auth_needs_setup.unwrap_or(false);
        page(ui, 440.0, |ui| {
            ui.add_space(24.0);
            ui.label(
                shared_ui::components::semibold(format!(
                    "Welcome to {}",
                    self.config.lan.display_name
                ))
                .size(22.0),
            );
            ui.add_space(12.0);
            if needs_setup {
                self.show_bootstrap(ui);
            } else {
                self.show_sign_in(ui);
            }
        });
    }

    fn show_bootstrap(&mut self, ui: &mut egui::Ui) {
        ui.label(shared_ui::components::semibold("Create the first administrator").size(17.0));
        ui.add_space(6.0);
        shared_ui::components::caption(
            ui,
            "No user accounts exist yet. Create an administrator account — \
             this is the login that can later add everyone's PIN or password \
             from the Users screen. Use a password of at least 8 characters.",
        );
        ui.add_space(12.0);
        crate::components::field(ui, "Username", &mut self.login_username, "e.g. owner", true);
        ui.add_space(8.0);
        credential_field(
            ui,
            "Password",
            &mut self.login_credential,
            "At least 8 characters",
        );
        ui.add_space(6.0);
        self.error_label(ui);
        ui.add_space(6.0);
        if shared_ui::components::primary_button(ui, "Create administrator").clicked() {
            self.do_bootstrap();
        }
    }

    fn show_sign_in(&mut self, ui: &mut egui::Ui) {
        ui.label(shared_ui::components::semibold("Log in").size(17.0));
        ui.add_space(6.0);
        shared_ui::components::caption(
            ui,
            "Use the PIN or password set for you by an administrator. \
             Wrong tries lock the account for a few minutes — ask an \
             administrator to reset it if you are locked out.",
        );
        ui.add_space(12.0);
        crate::components::field(
            ui,
            "Username",
            &mut self.login_username,
            "Your username",
            true,
        );
        ui.add_space(8.0);
        credential_field(
            ui,
            "PIN or password",
            &mut self.login_credential,
            "Your PIN or password",
        );
        ui.add_space(6.0);
        self.error_label(ui);
        ui.add_space(6.0);
        if shared_ui::components::primary_button(ui, "Log in").clicked() {
            self.do_login();
        }
    }

    pub fn show_change_credential(&mut self, ui: &mut egui::Ui) {
        let Some(user) = self.current_user.clone() else {
            return;
        };
        let is_password = credential_kind_for_role(&user.role) == CREDENTIAL_PASSWORD;
        page(ui, 440.0, |ui| {
            ui.add_space(24.0);
            ui.label(
                shared_ui::components::semibold(if is_password {
                    "Set a new password"
                } else {
                    "Set a new PIN"
                })
                .size(20.0),
            );
            ui.add_space(6.0);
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
            ui.add_space(12.0);
            credential_field(
                ui,
                "Temporary credential",
                &mut self.change_current,
                "Given to you by an administrator",
            );
            ui.add_space(8.0);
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
            ui.add_space(6.0);
            self.error_label(ui);
            ui.add_space(6.0);
            if shared_ui::components::primary_button(ui, "Save and continue").clicked() {
                self.do_change_credential();
            }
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
            Err(message) => self.login_error = clean(&message),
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

    /// Manual lock from the sidebar: ends the session server-side
    /// and returns to the login screen.
    pub(crate) fn lock_app(&mut self) {
        if let (Some(adapter), Some(token)) = (self.adapter.clone(), self.session_token.clone()) {
            let _ = adapter.logout(&self.rt, &token);
            self.adapter = Some(adapter.signed_out());
        }
        self.current_user = None;
        self.session_token = None;
        self.login_credential.clear();
        self.change_current.clear();
        self.change_new.clear();
        self.login_error.clear();
        self.auth_needs_setup = None;
        self.clinic.payroll_preview = None;
        self.needs_refresh = false;
        self.status = "Locked.".to_string();
    }
}
