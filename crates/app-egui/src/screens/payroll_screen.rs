//! Simple monthly payroll: pick a month, preview everyone's
//! PAYE/NSSF/take-home, then run once to lock it. Past runs open
//! their frozen payslip lines. Standard worklist tables throughout.

use crate::app::NotesApp;
use crate::components::table::{
    cell_pad, data_table, fixed, flex, header_label, header_label_right, link_cell, number_cell,
    text_cell, HEADER_HEIGHT, ROW_HEIGHT,
};
use crate::components::{empty_hint, section_card};
use app_core::domain::payroll::{PayrollPreview, PayrollRun};
use app_core::domain::staff::department_label;
use uuid::Uuid;

fn money(ugx: i64) -> String {
    format!("{ugx}")
}

fn totals_lines(
    ui: &mut egui::Ui,
    total_gross: i64,
    total_paye: i64,
    nssf_employee: i64,
    nssf_employer: i64,
    total_net: i64,
) {
    ui.add_space(8.0);
    ui.label(format!("Total gross: {} UGX", money(total_gross)));
    ui.label(format!("PAYE to remit to URA: {} UGX", money(total_paye)));
    ui.label(format!(
        "NSSF to remit: {} UGX (staff 5%: {} · clinic 10%: {})",
        money(nssf_employee + nssf_employer),
        money(nssf_employee),
        money(nssf_employer)
    ));
    ui.label(shared_ui::components::semibold(format!(
        "Take-home to staff: {} UGX",
        money(total_net)
    )));
}

impl NotesApp {
    pub fn show_payroll(&mut self, ui: &mut egui::Ui) {
        if !self.ensure_connected(ui) {
            return;
        }
        egui::ScrollArea::vertical()
            .id_salt("payroll_page_scroll")
            .show(ui, |ui| {
                self.payroll_month_card(ui);
                ui.add_space(12.0);
                if let Some(preview) = self.clinic.payroll_preview.clone() {
                    self.payroll_preview_card(ui, &preview);
                    ui.add_space(12.0);
                }
                self.payroll_runs_card(ui);
                if self.clinic.selected_payroll_run_id.is_some() {
                    ui.add_space(12.0);
                    self.payroll_detail_card(ui);
                }
            });
    }

    fn payroll_month_card(&mut self, ui: &mut egui::Ui) {
        section_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(shared_ui::components::semibold("Monthly payroll"));
                ui.add_space(12.0);
                ui.label("Month (YYYY-MM)");
                ui.add(
                    egui::TextEdit::singleline(&mut self.clinic.payroll_period)
                        .desired_width(90.0)
                        .hint_text("2026-12"),
                );
                if shared_ui::components::secondary_button(ui, "Calculate").clicked() {
                    self.calculate_payroll();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if shared_ui::components::primary_button(ui, "Run payroll").clicked() {
                        self.run_payroll();
                    }
                });
            });
            ui.add_space(6.0);
            shared_ui::components::caption(
                ui,
                "Calculate shows a preview for active staff with a salary set. \
                 Run payroll locks the month — a month can be run only once.",
            );
        });
    }

    fn payroll_preview_card(&mut self, ui: &mut egui::Ui, preview: &PayrollPreview) {
        section_card(ui, |ui| {
            ui.label(
                shared_ui::components::semibold(format!("Preview — {}", preview.period)).size(16.0),
            );
            ui.add_space(8.0);
            if preview.items.is_empty() {
                empty_hint(
                    ui,
                    "No active staff. Add staff with a salary on the Staff screen first.",
                );
                return;
            }
            data_table(ui)
                .id_salt("payroll_preview_table")
                .column(flex().at_least(150.0))
                .column(fixed(120.0))
                .column(fixed(110.0))
                .column(fixed(110.0))
                .column(fixed(130.0))
                .max_scroll_height(420.0)
                .header(HEADER_HEIGHT, |mut header| {
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Name")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "Gross")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "PAYE")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "NSSF 5%")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "Take-home")));
                })
                .body(|mut body| {
                    for item in &preview.items {
                        body.row(ROW_HEIGHT, |mut row| {
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    let label = if item.payable {
                                        item.staff_name.clone()
                                    } else {
                                        format!("{} (no salary set)", item.staff_name)
                                    };
                                    text_cell(ui, &label, item.payable);
                                });
                            });
                            if item.payable {
                                row.col(|ui| {
                                    cell_pad(ui, |ui| number_cell(ui, &money(item.gross_ugx)))
                                });
                                row.col(|ui| {
                                    cell_pad(ui, |ui| number_cell(ui, &money(item.paye_ugx)))
                                });
                                row.col(|ui| {
                                    cell_pad(ui, |ui| {
                                        number_cell(ui, &money(item.nssf_employee_ugx))
                                    })
                                });
                                row.col(|ui| {
                                    cell_pad(ui, |ui| number_cell(ui, &money(item.net_ugx)))
                                });
                            } else {
                                for _ in 0..4 {
                                    row.col(|ui| cell_pad(ui, |ui| text_cell(ui, "—", false)));
                                }
                            }
                        });
                    }
                });
            totals_lines(
                ui,
                preview.total_gross_ugx,
                preview.total_paye_ugx,
                preview.total_nssf_employee_ugx,
                preview.total_nssf_employer_ugx,
                preview.total_net_ugx,
            );
        });
    }

    fn payroll_runs_card(&mut self, ui: &mut egui::Ui) {
        let mut open_id: Option<Uuid> = None;
        let selected_id = self.clinic.selected_payroll_run_id;
        let runs = self.clinic.payroll_runs.clone();
        section_card(ui, |ui| {
            ui.label(
                shared_ui::components::semibold(format!("Past runs ({})", runs.len())).size(16.0),
            );
            ui.add_space(8.0);
            if runs.is_empty() {
                empty_hint(
                    ui,
                    "No payroll runs yet. Calculate a month above, then run it.",
                );
                return;
            }
            data_table(ui)
                .id_salt("payroll_runs_table")
                .column(fixed(96.0))
                .column(fixed(120.0))
                .column(fixed(110.0))
                .column(fixed(140.0))
                .column(fixed(130.0))
                .column(fixed(84.0))
                .max_scroll_height(300.0)
                .header(HEADER_HEIGHT, |mut header| {
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Month")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "Gross")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "PAYE")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "NSSF total")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "Take-home")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "Action")));
                })
                .body(|mut body| {
                    for run in &runs {
                        let is_selected = selected_id == Some(run.id);
                        let tip = format!("Payroll run for {}", run.period);
                        body.row(ROW_HEIGHT, |mut row| {
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    if link_cell(ui, &run.period, is_selected, &tip) {
                                        open_id = Some(run.id);
                                    }
                                });
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| number_cell(ui, &money(run.total_gross_ugx)))
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| number_cell(ui, &money(run.total_paye_ugx)))
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    number_cell(
                                        ui,
                                        &money(
                                            run.total_nssf_employee_ugx
                                                + run.total_nssf_employer_ugx,
                                        ),
                                    )
                                })
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| number_cell(ui, &money(run.total_net_ugx)))
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if shared_ui::components::secondary_compact(ui, "Open")
                                                .clicked()
                                            {
                                                open_id = Some(run.id);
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
            self.select_payroll_run(id);
        }
    }

    fn payroll_detail_card(&mut self, ui: &mut egui::Ui) {
        let run: Option<PayrollRun> = self
            .clinic
            .payroll_runs
            .iter()
            .find(|r| Some(r.id) == self.clinic.selected_payroll_run_id)
            .cloned();
        let Some(run) = run else {
            return;
        };
        let items = self.clinic.payroll_run_items.clone();
        section_card(ui, |ui| {
            ui.label(
                shared_ui::components::semibold(format!("Run {} — payslips", run.period))
                    .size(16.0),
            );
            ui.add_space(8.0);
            data_table(ui)
                .id_salt("payroll_detail_table")
                .column(flex().at_least(150.0))
                .column(fixed(120.0))
                .column(fixed(110.0))
                .column(fixed(110.0))
                .column(fixed(120.0))
                .column(fixed(130.0))
                .max_scroll_height(420.0)
                .header(HEADER_HEIGHT, |mut header| {
                    header.col(|ui| cell_pad(ui, |ui| header_label(ui, "Name")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "Gross")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "PAYE")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "NSSF staff")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "NSSF clinic")));
                    header.col(|ui| cell_pad(ui, |ui| header_label_right(ui, "Take-home")));
                })
                .body(|mut body| {
                    for item in &items {
                        let name_label = format!(
                            "{} ({})",
                            item.staff_name,
                            department_label(&item.department)
                        );
                        body.row(ROW_HEIGHT, |mut row| {
                            row.col(|ui| cell_pad(ui, |ui| text_cell(ui, &name_label, true)));
                            row.col(|ui| {
                                cell_pad(ui, |ui| number_cell(ui, &money(item.gross_ugx)))
                            });
                            row.col(|ui| cell_pad(ui, |ui| number_cell(ui, &money(item.paye_ugx))));
                            row.col(|ui| {
                                cell_pad(ui, |ui| number_cell(ui, &money(item.nssf_employee_ugx)))
                            });
                            row.col(|ui| {
                                cell_pad(ui, |ui| number_cell(ui, &money(item.nssf_employer_ugx)))
                            });
                            row.col(|ui| cell_pad(ui, |ui| number_cell(ui, &money(item.net_ugx))));
                        });
                    }
                });
            totals_lines(
                ui,
                run.total_gross_ugx,
                run.total_paye_ugx,
                run.total_nssf_employee_ugx,
                run.total_nssf_employer_ugx,
                run.total_net_ugx,
            );
        });
    }

    fn calculate_payroll(&mut self) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let period = self.clinic.payroll_period.clone();
        match adapter.preview_payroll(&self.rt, &period) {
            Ok(preview) => {
                self.status = format!(
                    "Preview for {}: take-home total {} UGX.",
                    preview.period, preview.total_net_ugx
                );
                self.clinic.payroll_preview = Some(preview);
            }
            Err(message) => self.status = format!("Payroll preview failed: {message}"),
        }
    }

    fn run_payroll(&mut self) {
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let period = self.clinic.payroll_period.clone();
        match adapter.finalize_payroll(&self.rt, &period) {
            Ok(detail) => {
                self.status = format!(
                    "Payroll run for {} saved. Take-home total {} UGX.",
                    detail.run.period, detail.run.total_net_ugx
                );
                self.clinic.payroll_preview = None;
                self.clinic.selected_payroll_run_id = Some(detail.run.id);
                self.clinic.payroll_run_items = detail.items;
                self.needs_refresh = true;
            }
            Err(message) => self.status = format!("Run payroll failed: {message}"),
        }
    }

    fn select_payroll_run(&mut self, id: Uuid) {
        self.clinic.selected_payroll_run_id = Some(id);
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        match adapter.get_payroll_run(&self.rt, id) {
            Ok(detail) => self.clinic.payroll_run_items = detail.items,
            Err(message) => {
                self.clinic.payroll_run_items.clear();
                self.status = format!("Could not load payroll run: {message}");
            }
        }
    }
}
