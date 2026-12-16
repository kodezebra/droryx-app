//! User accounts (Admin only): list, create a login for a staff
//! member (or an unlinked support account), reset credentials,
//! activate/deactivate. Role picker shows a plain-language hint
//! for the selected role and which credential kind it uses.

use crate::app::NotesApp;
use crate::components::status::status_badge;
use crate::components::table::{
    cell_pad, data_table, fixed, flex, header_label, header_label_right, link_cell, table_empty,
    table_toolbar, text_cell, HEADER_HEIGHT, ROW_HEIGHT,
};
use crate::components::{
    empty_hint, field, form_column, pane_left_width, section_card, wide_enough, PANE_BREAKPOINT,
};
use crate::screens::login_screen::credential_field;
use app_core::domain::staff::StaffMember;
use app_core::domain::users::{
    credential_kind_for_role, role_hint, role_label, AppUser, CreateUserInput, CREDENTIAL_PASSWORD,
    ROLES,
};
use uuid::Uuid;

fn clean(message: &str) -> String {
    message
        .strip_prefix("validation: ")
        .unwrap_or(message)
        .to_string()
}

/// Staff picker dropdown: stored value is the staff id (or None).
fn staff_picker(ui: &mut egui::Ui, value: &mut Option<Uuid>, staff: &[StaffMember]) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = shared_ui::tokens::SPACING.xs;
        shared_ui::components::field_label(ui, "Staff member");
        let display = match value {
            Some(id) => staff
                .iter()
                .find(|m| m.id == *id)
                .map(|m| format!("{} — {}", m.full_name, m.job_title))
                .unwrap_or_else(|| "Choose…".to_string()),
            None => "No staff member (e.g. dev support)".to_string(),
        };
        egui::ComboBox::from_id_salt("user_staff")
            .selected_text(display)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(value.is_none(), "No staff member (e.g. dev support)")
                    .clicked()
                {
                    *value = None;
                }
                for member in staff {
                    let label = format!("{} — {}", member.full_name, member.job_title);
                    if ui
                        .selectable_label(*value == Some(member.id), label)
                        .clicked()
                    {
                        *value = Some(member.id);
                    }
                }
            });
    });
}

/// Role dropdown: stored value is the role code, shown label is friendly.
fn role_picker(ui: &mut egui::Ui, value: &mut String) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = shared_ui::tokens::SPACING.xs;
        shared_ui::components::field_label(ui, "App role");
        egui::ComboBox::from_id_salt("user_role")
            .selected_text(role_label(value))
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for role in ROLES {
                    if ui
                        .selectable_label(value == role, role_label(role))
                        .clicked()
                    {
                        *value = role.to_string();
                    }
                }
            });
    });
}

impl NotesApp {
    pub fn show_users(&mut self, ui: &mut egui::Ui) {
        if !self.ensure_connected(ui) {
            return;
        }
        let is_admin = self
            .current_user
            .as_ref()
            .is_some_and(|u| u.role == "ADMIN");
        if !is_admin {
            empty_hint(ui, "User accounts can only be managed by an administrator.");
            return;
        }
        if wide_enough(ui, PANE_BREAKPOINT) {
            let left_w = pane_left_width(ui.available_width(), 480.0);
            egui_extras::StripBuilder::new(ui)
                .size(egui_extras::Size::exact(left_w))
                .size(egui_extras::Size::remainder())
                .cell_layout(egui::Layout::top_down(egui::Align::LEFT))
                .horizontal(|mut strip| {
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                self.users_table(ui, f32::INFINITY);
                            });
                    });
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                self.user_side_pane(ui);
                            });
                    });
                });
        } else {
            self.users_table(ui, 300.0);
            ui.add_space(12.0);
            self.user_side_pane(ui);
        }
    }

    fn users_table(&mut self, ui: &mut egui::Ui, max_height: f32) {
        let mut open_id: Option<Uuid> = None;
        let selected_id = self.clinic.selected_user_id;
        let total = self.clinic.app_users.len();
        let needle = self.clinic.user_filter.trim().to_lowercase();
        let staff = self.clinic.staff.clone();
        let users: Vec<AppUser> = self
            .clinic
            .app_users
            .iter()
            .filter(|user| {
                if needle.is_empty() {
                    return true;
                }
                let staff_name = user
                    .staff_id
                    .and_then(|id| staff.iter().find(|m| m.id == id))
                    .map(|m| m.full_name.to_lowercase())
                    .unwrap_or_default();
                user.username.to_lowercase().contains(&needle)
                    || staff_name.contains(&needle)
                    || role_label(&user.role).to_lowercase().contains(&needle)
            })
            .cloned()
            .collect();
        section_card(ui, |ui| {
            table_toolbar(
                ui,
                &format!("Users ({total})"),
                &mut self.clinic.user_filter,
                "Filter username or name…",
            );
            if total == 0 {
                empty_hint(
                    ui,
                    "No users yet. Create the first login with the form on the right.",
                );
                return;
            }
            if users.is_empty() {
                table_empty(ui, "No users match this filter.");
                return;
            }
            data_table(ui)
                .id_salt("users_table")
                .column(fixed(130.0))
                .column(flex().at_least(130.0))
                .column(fixed(110.0))
                .column(fixed(84.0))
                .column(fixed(84.0))
                .max_scroll_height(max_height)
                .header(HEADER_HEIGHT, |mut header| {
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Username")));
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Staff")));
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Role")));
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Status")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "Action")));
                })
                .body(|mut body| {
                    for user in &users {
                        let is_selected = selected_id == Some(user.id);
                        let staff_label = user
                            .staff_id
                            .and_then(|id| staff.iter().find(|m| m.id == id))
                            .map(|m| m.full_name.clone())
                            .unwrap_or_else(|| "—".to_string());
                        let tip = format!(
                            "{} · {} · {}",
                            user.username,
                            role_label(&user.role),
                            if user.active { "Active" } else { "Inactive" }
                        );
                        body.row(ROW_HEIGHT, |mut row| {
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    if link_cell(ui, &user.username, is_selected, &tip) {
                                        open_id = Some(user.id);
                                    }
                                });
                            });
                            row.col(|ui| cell_pad(ui, |ui| text_cell(ui, &staff_label, false)));
                            row.col(|ui| {
                                cell_pad(ui, |ui| text_cell(ui, &role_label(&user.role), false))
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    status_badge(
                                        ui,
                                        if user.active { "ACTIVE" } else { "INACTIVE" },
                                    )
                                });
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if shared_ui::components::secondary_compact(ui, "Open")
                                                .clicked()
                                            {
                                                open_id = Some(user.id);
                                            }
                                        },
                                    );
                                });
                            });
                        });
                    }
                });
        });
        if let Some(id) = open_id {
            self.clinic.selected_user_id = Some(id);
            self.clinic.user_reset_credential.clear();
        }
    }

    fn user_side_pane(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt("user_side_scroll")
            .show(ui, |ui| {
                if self.clinic.selected_user_id.is_some() {
                    self.user_detail_card(ui);
                } else {
                    self.user_create_card(ui);
                }
            });
    }

    fn user_create_card(&mut self, ui: &mut egui::Ui) {
        let staff = self.clinic.staff.clone();
        let role = self.clinic.user_role.clone();
        let kind = credential_kind_for_role(&role);
        let is_password = kind == CREDENTIAL_PASSWORD;
        section_card(ui, |ui| {
            ui.label(shared_ui::components::semibold("New user").size(17.0));
            ui.add_space(10.0);
            form_column(ui, 560.0, |ui| {
                staff_picker(ui, &mut self.clinic.user_staff_id, &staff);
                ui.add_space(8.0);
                field(
                    ui,
                    "Username",
                    &mut self.clinic.user_username,
                    "e.g. jane.nurse",
                    true,
                );
                ui.add_space(8.0);
                role_picker(ui, &mut self.clinic.user_role);
                ui.add_space(4.0);
                shared_ui::components::caption(ui, &role_hint(&role));
                ui.add_space(8.0);
                credential_field(
                    ui,
                    if is_password { "Password" } else { "PIN" },
                    &mut self.clinic.user_credential,
                    if is_password {
                        "At least 8 characters"
                    } else {
                        "4–8 digits — this person changes it at first login"
                    },
                );
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if shared_ui::components::primary_button(ui, "Create user").clicked() {
                        self.create_user();
                    }
                });
            });
        });
    }

    fn user_detail_card(&mut self, ui: &mut egui::Ui) {
        let Some(user) = self
            .clinic
            .selected_user_id
            .and_then(|id| self.clinic.app_users.iter().find(|u| u.id == id).cloned())
        else {
            return;
        };
        let staff_label = user
            .staff_id
            .and_then(|id| {
                self.clinic
                    .staff
                    .iter()
                    .find(|m| m.id == id)
                    .map(|m| format!("{} ({})", m.full_name, m.job_title))
            })
            .unwrap_or_else(|| "No staff member linked".to_string());
        let is_password = user.credential_kind == CREDENTIAL_PASSWORD;
        section_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(shared_ui::components::semibold(&user.username).size(17.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if shared_ui::components::secondary_compact(ui, "+ New user").clicked() {
                        self.clinic.selected_user_id = None;
                        self.clinic.user_reset_credential.clear();
                    }
                });
            });
            ui.add_space(6.0);
            ui.label(format!("Staff: {staff_label}"));
            ui.label(format!("Role: {}", role_label(&user.role)));
            shared_ui::components::caption(ui, &role_hint(&user.role));
            ui.label(format!(
                "Login: {} · Status: {}",
                if is_password { "Password" } else { "PIN" },
                if user.active { "Active" } else { "Inactive" }
            ));
            if user.must_change {
                shared_ui::components::caption(ui, "Must set their own credential at next login.");
            }
            ui.add_space(12.0);
            form_column(ui, 560.0, |ui| {
                credential_field(
                    ui,
                    if is_password {
                        "Reset password"
                    } else {
                        "Reset PIN"
                    },
                    &mut self.clinic.user_reset_credential,
                    if is_password {
                        "At least 8 characters"
                    } else {
                        "4–8 digits"
                    },
                );
                ui.add_space(8.0);
                shared_ui::components::caption(
                    ui,
                    "The user must change this at next login. Their current sessions end now.",
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if shared_ui::components::secondary_button(ui, "Reset credential").clicked() {
                        self.reset_selected_user_credential();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let label = if user.active {
                            "Deactivate user"
                        } else {
                            "Activate user"
                        };
                        if shared_ui::components::secondary_button(ui, label).clicked() {
                            self.toggle_selected_user_active();
                        }
                    });
                });
                if user.active {
                    ui.add_space(4.0);
                    shared_ui::components::caption(
                        ui,
                        "Deactivating blocks login immediately and ends their sessions. The record is kept.",
                    );
                }
            });
        });
    }

    fn actor_id(&self) -> String {
        self.current_user
            .as_ref()
            .map(|u| u.user_id.to_string())
            .unwrap_or_else(|| "host".to_string())
    }

    fn create_user(&mut self) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let input = CreateUserInput {
            staff_id: self.clinic.user_staff_id,
            username: self.clinic.user_username.clone(),
            credential: self.clinic.user_credential.clone(),
            role: self.clinic.user_role.clone(),
        };
        match adapter.create_user(&self.rt, &self.actor_id(), input) {
            Ok(user) => {
                self.status = format!(
                    "Created user {} ({}).",
                    user.username,
                    role_label(&user.role)
                );
                self.clinic.user_credential.clear();
                self.clinic.selected_user_id = Some(user.id);
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Create user failed: {}", clean(&message)),
        }
    }

    fn reset_selected_user_credential(&mut self) {
        let (Some(adapter), Some(id)) = (self.adapter.clone(), self.clinic.selected_user_id) else {
            return;
        };
        let credential = self.clinic.user_reset_credential.clone();
        match adapter.reset_user_credential(&self.rt, &self.actor_id(), id, &credential) {
            Ok(user) => {
                self.status = format!(
                    "Credential reset for {}. They must change it at next login.",
                    user.username
                );
                self.clinic.user_reset_credential.clear();
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Reset credential failed: {}", clean(&message)),
        }
    }

    fn toggle_selected_user_active(&mut self) {
        let (Some(adapter), Some(id)) = (self.adapter.clone(), self.clinic.selected_user_id) else {
            return;
        };
        let currently_active = self
            .clinic
            .app_users
            .iter()
            .find(|u| u.id == id)
            .map(|u| u.active)
            .unwrap_or(false);
        match adapter.set_user_active(&self.rt, &self.actor_id(), id, !currently_active) {
            Ok(user) => {
                self.status = format!(
                    "{} {}.",
                    user.username,
                    if user.active {
                        "activated"
                    } else {
                        "deactivated"
                    }
                );
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Update user failed: {}", clean(&message)),
        }
    }
}
