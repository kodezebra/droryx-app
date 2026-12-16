use crate::app::{ConfirmAction, NotesApp, Phase};
use std::time::Instant;

/// Best-effort platform URL opener for the local server page.
fn open_url(url: &str) {
    #[cfg(windows)]
    let opener = "explorer";
    #[cfg(target_os = "macos")]
    let opener = "open";
    #[cfg(all(not(windows), not(target_os = "macos")))]
    let opener = "xdg-open";
    let _ = std::process::Command::new(opener).arg(url).spawn();
}

fn format_ago(at: Instant) -> String {
    let secs = at.elapsed().as_secs();
    if secs < 60 {
        format!("{secs}s ago")
    } else if secs < 3600 {
        format!("{}m ago", secs / 60)
    } else {
        format!("{}h ago", secs / 3600)
    }
}

impl NotesApp {
    /// Persistent state line under the tabs: hosts always see that
    /// they are sharing (and where); disconnected clients see why
    /// and get a Retry instead of a silent dead list.
    pub(crate) fn show_banner(&mut self, ui: &mut egui::Ui) {
        if self.phase != Phase::Running {
            return;
        }
        if self.is_host {
            let address = format!(
                "{}:{}",
                self.host_lan_ip.as_deref().unwrap_or("this computer"),
                self.host_port.unwrap_or(self.config.lan.port)
            );
            egui::Panel::top("host_banner").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("● Sharing")
                            .color(shared_ui::theme::current(ui.ctx()).success)
                            .strong(),
                    );
                    ui.label(format!("Other computers can connect at {address}"));
                    if shared_ui::components::quiet_compact(ui, "Copy address").clicked() {
                        ui.ctx().copy_text(format!("http://{address}"));
                    }
                    if shared_ui::components::quiet_compact(ui, "Server page").clicked() {
                        let port = self.host_port.unwrap_or(self.config.lan.port);
                        open_url(&format!("http://127.0.0.1:{port}/ui"));
                    }
                    ui.label("(keeps running if you close this window)");
                });
            });
        } else if !self.is_standalone
            && self.adapter.is_none()
            && self.settings.last_host_id.is_some()
        {
            let last = self
                .last_contact_at
                .map(|at| format!(" Last connected {}.", format_ago(at)))
                .unwrap_or_default();
            egui::Panel::top("host_banner").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "● Can't reach the host computer right now.{last}"
                        ))
                        .color(shared_ui::theme::current(ui.ctx()).warning)
                        .strong(),
                    );
                    if shared_ui::components::secondary_compact(ui, "Retry").clicked() {
                        self.connect_failures = 0;
                        self.next_connect_retry = None;
                        self.ensure_browsing();
                        self.attempt_saved_connection();
                    }
                });
            });
        }
    }

    /// Confirmation before leaving Host role while sharing —
    /// silently stopping was the recurring "clients can't reach
    /// it" trap. (Closing the window never stops the host now.)
    pub(crate) fn show_confirm_dialog(&mut self, ui: &mut egui::Ui) {
        let Some(action) = self.confirm_action else {
            return;
        };
        let (title, text, stop_label) = match action {
            ConfirmAction::Standalone => (
                "Stop sharing?",
                "Other computers will no longer be able to connect to this one.",
                "Stop sharing",
            ),
            ConfirmAction::Picker => (
                "Stop sharing?",
                "This computer will stop being the host. Other computers will disconnect.",
                "Stop & choose setup",
            ),
        };
        let mut keep = false;
        let mut stop = false;
        egui::Window::new(title)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                ui.label(text);
                shared_ui::components::footer(ui, |ui| {
                    if shared_ui::components::destructive_button(ui, stop_label).clicked() {
                        stop = true;
                    }
                    if shared_ui::components::secondary_button(ui, "Keep sharing").clicked() {
                        keep = true;
                    }
                });
            });
        if keep {
            self.confirm_action = None;
        }
        if stop {
            self.confirm_action = None;
            match action {
                ConfirmAction::Standalone => match self.enter_standalone() {
                    Ok(()) => {
                        self.save_settings();
                        self.status = "Standalone again. Sharing stopped.".into();
                    }
                    Err(e) => self.status = e,
                },
                ConfirmAction::Picker => self.back_to_picker(),
            }
        }
    }
}
