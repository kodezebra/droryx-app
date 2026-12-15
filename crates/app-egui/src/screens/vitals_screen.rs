use crate::app::NotesApp;
use crate::components::anomaly_pill;
use crate::screens::clinic_state::{parse_opt_f64, parse_opt_i64};
use app_core::domain::clinical::{EncounterDetail, Vitals, VitalsInput};
use shared_ui::components as ui;

/// Informational adult vital-sign anomaly flags (`(label, severe)`).
/// Never blocks workflow — calm visual nudges only.
pub fn vital_flags(v: &Vitals) -> Vec<(&'static str, bool)> {
    let mut flags = Vec::new();
    if let Some(t) = v.temperature {
        if t >= 39.5 {
            flags.push(("High fever", true));
        } else if t >= 38.0 {
            flags.push(("Fever", false));
        } else if t < 35.5 {
            flags.push(("Low temp", false));
        }
    }
    if let (Some(s), Some(d)) = (v.blood_pressure_systolic, v.blood_pressure_diastolic) {
        if s >= 180 || d >= 120 {
            flags.push(("Severe high BP", true));
        } else if s >= 140 || d >= 90 {
            flags.push(("Elevated BP", false));
        } else if s < 90 {
            flags.push(("Low BP", true));
        }
    }
    if let Some(p) = v.pulse {
        if !(45..=130).contains(&p) {
            flags.push(("Critical pulse", true));
        } else if !(60..=100).contains(&p) {
            flags.push(("Abnormal pulse", false));
        }
    }
    if let Some(s) = v.spo2 {
        if s < 90 {
            flags.push(("Critical SpO2", true));
        } else if s < 94 {
            flags.push(("Low SpO2", false));
        }
    }
    if let Some(r) = v.respiratory_rate {
        if !(12..=22).contains(&r) {
            flags.push(("Abnormal RR", false));
        }
    }
    if let Some(g) = v.blood_glucose {
        if g < 3.9 {
            flags.push(("Low glucose", true));
        } else if g > 11.1 {
            flags.push(("High glucose", false));
        }
    }
    flags
}

/// Auto-calculated BMI (`kg / m^2`) when both weight (kg) and height (cm) exist.
pub fn compute_bmi(weight_kg: Option<f64>, height_cm: Option<f64>) -> Option<f64> {
    let (w, h) = (weight_kg?, height_cm?);
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let m = h / 100.0;
    Some(w / (m * m))
}

impl NotesApp {
    pub(crate) fn vitals_section(
        &mut self,
        ui: &mut egui::Ui,
        detail: &EncounterDetail,
        closed: bool,
    ) {
        crate::components::section_card(ui, |ui| {
            ui.label(ui::semibold("Vitals / triage"));
            ui.add_space(6.0);
            if let Some(latest) = detail.vitals.last() {
                let mut parts: Vec<String> = Vec::new();
                if let Some(t) = latest.temperature {
                    parts.push(format!("Temp {t} °C"));
                }
                if let (Some(s), Some(d)) = (
                    latest.blood_pressure_systolic,
                    latest.blood_pressure_diastolic,
                ) {
                    parts.push(format!("BP {s}/{d}"));
                }
                if let Some(p) = latest.pulse {
                    parts.push(format!("Pulse {p}"));
                }
                if let Some(r) = latest.respiratory_rate {
                    parts.push(format!("Resp {r}"));
                }
                if let Some(s) = latest.spo2 {
                    parts.push(format!("SpO2 {s}%"));
                }
                if let Some(w) = latest.weight {
                    parts.push(format!("Weight {w} kg"));
                }
                if let Some(h) = latest.height {
                    parts.push(format!("Height {h} cm"));
                }
                if let Some(g) = latest.blood_glucose {
                    parts.push(format!("Glucose {g}"));
                }
                if let Some(p) = latest.pain_score {
                    parts.push(format!("Pain {p}/10"));
                }
                if let Some(bmi) = compute_bmi(latest.weight, latest.height) {
                    parts.push(format!("BMI {bmi:.1}"));
                }
                ui.label(parts.join(" · "));
                let flags = vital_flags(latest);
                if !flags.is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for (label, severe) in flags {
                            anomaly_pill(ui, label, severe);
                        }
                    });
                }
                ui.label(
                    egui::RichText::new(latest.recorded_at.format("%Y-%m-%d %H:%M").to_string())
                        .small()
                        .color(ui.visuals().weak_text_color()),
                );
            } else {
                ui.label("No vitals recorded for this visit yet.");
            }
            if !closed {
                ui.add_space(10.0);
                ui.columns(3, |cols| {
                    let (w0, w1, w2) = (
                        cols[0].available_width(),
                        cols[1].available_width(),
                        cols[2].available_width(),
                    );
                    unit_into(
                        &mut cols[0],
                        "Temperature",
                        &mut self.clinic.v_temp,
                        "°C",
                        w0,
                    );
                    unit_into(&mut cols[0], "Pulse", &mut self.clinic.v_pulse, "/min", w0);
                    unit_into(&mut cols[0], "SpO₂", &mut self.clinic.v_spo2, "%", w0);
                    unit_into(
                        &mut cols[1],
                        "BP systolic",
                        &mut self.clinic.v_bp_sys,
                        "mmHg",
                        w1,
                    );
                    unit_into(
                        &mut cols[1],
                        "BP diastolic",
                        &mut self.clinic.v_bp_dia,
                        "mmHg",
                        w1,
                    );
                    unit_into(&mut cols[1], "Resp rate", &mut self.clinic.v_rr, "/min", w1);
                    unit_into(&mut cols[2], "Weight", &mut self.clinic.v_weight, "kg", w2);
                    unit_into(&mut cols[2], "Height", &mut self.clinic.v_height, "cm", w2);
                    unit_into(
                        &mut cols[2],
                        "Glucose",
                        &mut self.clinic.v_glucose,
                        "mmol/L",
                        w2,
                    );
                    unit_into(
                        &mut cols[2],
                        "Pain score",
                        &mut self.clinic.v_pain,
                        "/10",
                        w2,
                    );
                });
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if ui::secondary_button(ui, "Record vitals").clicked() {
                        self.record_vitals();
                    }
                    if detail.vitals.last().is_some()
                        && ui::quiet_button(ui, "Repeat last recorded").clicked()
                    {
                        self.copy_last_vitals(detail);
                    }
                });
            }
        });
    }

    fn copy_last_vitals(&mut self, detail: &EncounterDetail) {
        let Some(last) = detail.vitals.last() else {
            return;
        };
        let fmt_f = |value: Option<f64>| value.map(|v| v.to_string()).unwrap_or_default();
        let fmt_i = |value: Option<i64>| value.map(|v| v.to_string()).unwrap_or_default();
        self.clinic.v_temp = fmt_f(last.temperature);
        self.clinic.v_bp_sys = fmt_i(last.blood_pressure_systolic);
        self.clinic.v_bp_dia = fmt_i(last.blood_pressure_diastolic);
        self.clinic.v_pulse = fmt_i(last.pulse);
        self.clinic.v_rr = fmt_i(last.respiratory_rate);
        self.clinic.v_spo2 = fmt_i(last.spo2);
        self.clinic.v_weight = fmt_f(last.weight);
        self.clinic.v_height = fmt_f(last.height);
        self.clinic.v_glucose = fmt_f(last.blood_glucose);
        self.clinic.v_pain = fmt_i(last.pain_score);
        self.status = "Last vitals copied into the form — edit, then Record.".into();
    }

    fn record_vitals(&mut self) {
        let (Some(adapter), Some(encounter_id)) =
            (self.adapter.clone(), self.clinic.selected_encounter_id)
        else {
            return;
        };
        let c = &self.clinic;
        let input = VitalsInput {
            temperature: parse_opt_f64(&c.v_temp),
            blood_pressure_systolic: parse_opt_i64(&c.v_bp_sys),
            blood_pressure_diastolic: parse_opt_i64(&c.v_bp_dia),
            pulse: parse_opt_i64(&c.v_pulse),
            respiratory_rate: parse_opt_i64(&c.v_rr),
            spo2: parse_opt_i64(&c.v_spo2),
            weight: parse_opt_f64(&c.v_weight),
            height: parse_opt_f64(&c.v_height),
            blood_glucose: parse_opt_f64(&c.v_glucose),
            pain_score: parse_opt_i64(&c.v_pain),
        };
        match adapter.add_vitals(&self.rt, encounter_id, input) {
            Ok(_) => {
                self.clinic.clear_vitals_form();
                self.status = "Vitals recorded.".into();
                self.reload_encounter();
            }
            Err(message) => self.status = format!("Record vitals failed: {message}"),
        }
    }
}

fn unit_into(ui: &mut egui::Ui, label: &str, value: &mut String, unit: &str, width: f32) {
    // unit_input renders its own label above the field.
    ui::unit_input(ui, label, value, "", unit, None, width);
}
