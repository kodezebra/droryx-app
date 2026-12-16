//! Staff directory (simple HR): standard worklist table on the left
//! (toolbar, filter dropdowns, `data_table`), add/edit form on the
//! right. Leaving is setting status to Inactive, never deleting.

use crate::app::NotesApp;
use crate::components::status::status_badge;
use crate::components::table::{
    cell_pad, data_table, fixed, flex, header_label, header_label_right, link_cell, table_empty,
    table_toolbar, text_cell, HEADER_HEIGHT, ROW_HEIGHT,
};
use crate::components::{
    combo_field, empty_hint, field, form_column, form_grid_2, pane_left_width, section_card,
    wide_enough, PANE_BREAKPOINT,
};
use app_core::domain::staff::{department_label, StaffInput, StaffMember, DEPARTMENTS, STATUSES};
use uuid::Uuid;

/// Compact inline filter dropdown: stored value is the code,
/// displayed/popup text is the friendly label. Empty value shows
/// (and selects) the first option — the "All" entry.
fn filter_dropdown(
    ui: &mut egui::Ui,
    value: &mut String,
    options: &[(&str, &str)],
    id_salt: &str,
    width: f32,
) {
    let effective: String = if value.is_empty() {
        options
            .first()
            .map(|(v, _)| (*v).to_string())
            .unwrap_or_else(|| "ALL".to_string())
    } else {
        value.clone()
    };
    let display = options
        .iter()
        .find(|(v, _)| *v == effective)
        .map(|(_, label)| *label)
        .unwrap_or(effective.as_str());
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(display)
        .width(width)
        .show_ui(ui, |ui| {
            for (option_value, label) in options {
                if ui
                    .selectable_label(effective.as_str() == *option_value, *label)
                    .clicked()
                {
                    *value = (*option_value).to_string();
                }
            }
        });
}

fn opt(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

impl NotesApp {
    pub fn show_staff(&mut self, ui: &mut egui::Ui) {
        if !self.ensure_connected(ui) {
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
                                self.staff_table(ui, f32::INFINITY);
                            });
                    });
                    strip.cell(|ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(shared_ui::tokens::SPACING.md as i8))
                            .show(ui, |ui| {
                                self.staff_form(ui);
                            });
                    });
                });
        } else {
            self.staff_table(ui, 300.0);
            ui.add_space(12.0);
            self.staff_form(ui);
        }
    }

    fn staff_table(&mut self, ui: &mut egui::Ui, max_height: f32) {
        let mut open_id: Option<Uuid> = None;
        let selected_id = self.clinic.selected_staff_id;
        let total = self.clinic.staff.len();
        let needle = self.clinic.staff_filter.trim().to_lowercase();
        let status_filter = self.clinic.staff_status_filter.clone();
        let dept_filter = self.clinic.staff_department_filter.clone();
        let staff: Vec<StaffMember> = self
            .clinic
            .staff
            .iter()
            .filter(|member| {
                if !status_filter.is_empty()
                    && status_filter != "ALL"
                    && member.status != status_filter
                {
                    return false;
                }
                if !dept_filter.is_empty()
                    && dept_filter != "ALL"
                    && member.department != dept_filter
                {
                    return false;
                }
                if needle.is_empty() {
                    return true;
                }
                format!(
                    "{} {} {}",
                    member.full_name.to_lowercase(),
                    member.phone.clone().unwrap_or_default().to_lowercase(),
                    department_label(&member.department).to_lowercase(),
                )
                .contains(&needle)
            })
            .cloned()
            .collect();
        section_card(ui, |ui| {
            table_toolbar(
                ui,
                &format!("Staff ({total})"),
                &mut self.clinic.staff_filter,
                "Filter name, phone or department…",
            );
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Status").color(ui.visuals().weak_text_color()));
                filter_dropdown(
                    ui,
                    &mut self.clinic.staff_status_filter,
                    &[
                        ("ALL", "All"),
                        ("ACTIVE", "Active"),
                        ("ON_LEAVE", "On leave"),
                        ("INACTIVE", "Inactive"),
                    ],
                    "staff_status_filter",
                    130.0,
                );
                ui.add_space(12.0);
                ui.label(egui::RichText::new("Department").color(ui.visuals().weak_text_color()));
                let mut dept_options = vec![("ALL", "All departments".to_string())];
                for dept in DEPARTMENTS {
                    dept_options.push((dept, department_label(dept)));
                }
                let dept_options: Vec<(&str, &str)> = dept_options
                    .iter()
                    .map(|(value, label)| (*value, label.as_str()))
                    .collect();
                filter_dropdown(
                    ui,
                    &mut self.clinic.staff_department_filter,
                    &dept_options,
                    "staff_department_filter",
                    170.0,
                );
            });
            ui.add_space(6.0);
            if total == 0 {
                empty_hint(
                    ui,
                    "No staff yet. Add the first person with the form on the right.",
                );
                return;
            }
            if staff.is_empty() {
                table_empty(ui, "No staff match this filter.");
                return;
            }
            data_table(ui)
                .column(flex().at_least(140.0))
                .column(fixed(112.0))
                .column(fixed(96.0))
                .column(fixed(84.0))
                .max_scroll_height(max_height)
                .header(HEADER_HEIGHT, |mut header| {
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Name")));
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Department")));
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Status")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "Action")));
                })
                .body(|mut body| {
                    for member in &staff {
                        let is_selected = selected_id == Some(member.id);
                        let mut tip = format!(
                            "{} · {} · {}",
                            member.full_name,
                            department_label(&member.department),
                            member.status
                        );
                        if let Some(phone) = &member.phone {
                            tip.push_str(&format!(" · {phone}"));
                        }
                        if let Some(start) = &member.start_date {
                            tip.push_str(&format!(" · since {start}"));
                        }
                        body.row(ROW_HEIGHT, |mut row| {
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    if link_cell(ui, &member.full_name, is_selected, &tip) {
                                        open_id = Some(member.id);
                                    }
                                });
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    text_cell(ui, &department_label(&member.department), false);
                                });
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    status_badge(ui, &member.status);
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
                                                open_id = Some(member.id);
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
            self.select_staff(id);
        }
    }

    fn staff_form(&mut self, ui: &mut egui::Ui) {
        let editing = self.clinic.editing_staff_id.is_some();
        egui::ScrollArea::vertical().show(ui, |ui| {
            section_card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(shared_ui::components::semibold(if editing {
                        "Edit staff member"
                    } else {
                        "New staff member"
                    }));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if shared_ui::components::secondary_compact(ui, "+ New staff").clicked() {
                            self.clear_staff_form();
                        }
                    });
                });
                ui.add_space(10.0);
                form_column(ui, 560.0, |ui| {
                    form_grid_2(ui, |cols| {
                        field(
                            &mut cols[0],
                            "Full name",
                            &mut self.clinic.staff_name,
                            "e.g. Jane Doe",
                            true,
                        );
                        combo_field(
                            &mut cols[0],
                            "Department",
                            &mut self.clinic.staff_department,
                            &DEPARTMENTS,
                            "staff_department",
                        );
                        field(
                            &mut cols[0],
                            "Phone",
                            &mut self.clinic.staff_phone,
                            "07… (optional)",
                            false,
                        );
                        combo_field(
                            &mut cols[1],
                            "Status",
                            &mut self.clinic.staff_status,
                            &STATUSES,
                            "staff_status",
                        );
                        field(
                            &mut cols[1],
                            "Start date",
                            &mut self.clinic.staff_start_date,
                            "2026-01-15 (optional)",
                            false,
                        );
                        field(
                            &mut cols[1],
                            "Monthly gross salary (UGX)",
                            &mut self.clinic.staff_salary,
                            "Whole shillings, e.g. 1200000 (optional)",
                            false,
                        );
                    });
                    ui.add_space(8.0);
                    shared_ui::components::caption(
                        ui,
                        "To mark someone as having left, set Status to INACTIVE and save — the record is kept.",
                    );
                    ui.add_space(12.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if shared_ui::components::primary_button(ui, "Save staff").clicked() {
                            self.save_staff();
                        }
                    });
                });
            });
        });
    }

    fn select_staff(&mut self, id: Uuid) {
        self.clinic.selected_staff_id = Some(id);
        if let Some(member) = self.clinic.staff.iter().find(|m| m.id == id).cloned() {
            self.fill_staff_form(&member);
        }
    }

    fn fill_staff_form(&mut self, member: &StaffMember) {
        self.clinic.editing_staff_id = Some(member.id);
        self.clinic.staff_name.clone_from(&member.full_name);
        self.clinic.staff_phone = member.phone.clone().unwrap_or_default();
        self.clinic.staff_department.clone_from(&member.department);
        self.clinic.staff_status.clone_from(&member.status);
        self.clinic.staff_start_date = member.start_date.clone().unwrap_or_default();
        self.clinic.staff_salary = if member.monthly_gross_ugx > 0 {
            member.monthly_gross_ugx.to_string()
        } else {
            String::new()
        };
    }

    fn clear_staff_form(&mut self) {
        self.clinic.editing_staff_id = None;
        self.clinic.selected_staff_id = None;
        self.clinic.staff_name.clear();
        self.clinic.staff_phone.clear();
        self.clinic.staff_department.clear();
        self.clinic.staff_status = "ACTIVE".into();
        self.clinic.staff_start_date.clear();
        self.clinic.staff_salary.clear();
    }

    fn save_staff(&mut self) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let salary_text = self.clinic.staff_salary.trim();
        let monthly_gross_ugx = if salary_text.is_empty() {
            0
        } else {
            match salary_text.parse::<i64>() {
                Ok(v) if v >= 0 => v,
                _ => {
                    self.status =
                        "Monthly gross salary must be whole shillings (0 or more).".into();
                    return;
                }
            }
        };
        let input = StaffInput {
            full_name: self.clinic.staff_name.clone(),
            phone: opt(&self.clinic.staff_phone),
            department: self.clinic.staff_department.clone(),
            status: self.clinic.staff_status.clone(),
            start_date: opt(&self.clinic.staff_start_date),
            monthly_gross_ugx,
        };
        let result = match self.clinic.editing_staff_id {
            Some(id) => adapter.update_staff(&self.rt, id, input),
            None => {
                let key = Uuid::new_v4().to_string();
                adapter.create_staff(&self.rt, input, Some(&key))
            }
        };
        match result {
            Ok(member) => {
                self.status = format!("Saved {} ({}).", member.full_name, member.status);
                self.clinic.selected_staff_id = Some(member.id);
                self.fill_staff_form(&member);
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Save staff failed: {message}"),
        }
    }
}
