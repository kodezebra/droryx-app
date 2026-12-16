use crate::adapter::ClinicAdapter;
use crate::screens::clinic_state::ClinicUi;
use crate::settings::{Role, Settings};
use crate::startup::ConnectOutcome;
use app_core::{AppState, ProductConfig};
use lan_net::discovery::{Advertiser, Browser, DiscoveredHost};
use lan_net::pairing::{PairStartInfo, PairingService};
use lan_net::store::default_token_store;
use lan_net::{ConnectionState, TokenStore};
use rusqlite::Connection;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Instant;
use tokio::runtime::Runtime;
use tokio::task::JoinHandle;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// No saved role yet: show the first-run picker.
    Picker,
    /// Role chosen (or forced by CLI): run the app.
    Running,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Dashboard,
    Patients,
    Queue,
    Consultation,
    Pharmacy,
    Laboratory,
    Billing,
    Accounts,
    Staff,
    Payroll,
    Users,
    Network,
    Settings,
}

/// Destructive transitions that need explicit confirmation while
/// this computer is hosting (closing the window, stopping sharing).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConfirmAction {
    CloseWindow,
    Standalone,
    Picker,
}

pub struct NotesApp {
    pub(crate) rt: Runtime,
    pub(crate) config: ProductConfig,
    pub(crate) data_dir: PathBuf,
    pub(crate) persist_settings: bool,
    pub(crate) settings: Settings,
    pub(crate) phase: Phase,
    pub(crate) is_host: bool,
    pub(crate) is_standalone: bool,
    pub(crate) device_id: String,
    pub(crate) device_name: String,
    pub(crate) token_store: Arc<dyn TokenStore>,
    pub(crate) local_state: Option<AppState>,
    pub(crate) pairing: Option<Arc<PairingService>>,
    pub(crate) host_db: Option<Arc<Mutex<Connection>>>,
    /// Kept alive while this host advertises on mDNS.
    pub(crate) _advertiser: Option<Advertiser>,
    pub(crate) server_handle: Option<JoinHandle<()>>,
    pub(crate) adapter: Option<ClinicAdapter>,
    /// Signed-in app user + session token (device pairing is separate).
    pub(crate) current_user: Option<app_core::domain::users::CurrentUser>,
    pub(crate) session_token: Option<String>,
    pub(crate) auth_needs_setup: Option<bool>,
    pub(crate) login_username: String,
    pub(crate) login_credential: String,
    pub(crate) login_error: String,
    pub(crate) login_users: Vec<app_core::domain::users::PublicUser>,
    pub(crate) login_users_tried: bool,
    pub(crate) change_current: String,
    pub(crate) change_new: String,
    pub(crate) connection: ConnectionState,
    pub(crate) screen: Screen,
    pub(crate) status: String,
    pub(crate) clinic: ClinicUi,
    pub(crate) needs_refresh: bool,
    pub(crate) hosts: Vec<DiscoveredHost>,
    pub(crate) browser: Option<Browser>,
    pub(crate) refresh_rx: Option<mpsc::Receiver<crate::background::RefreshOutcome>>,
    pub(crate) last_poll_at: Option<Instant>,
    pub(crate) poll_failures: u32,
    pub(crate) last_contact_at: Option<Instant>,
    pub(crate) last_device_check: Option<Instant>,
    pub(crate) device_ids_seen: Option<HashSet<String>>,
    pub(crate) connect_failures: u32,
    pub(crate) next_connect_retry: Option<Instant>,
    pub(crate) host_lan_ip: Option<String>,
    pub(crate) host_port: Option<u16>,
    pub(crate) confirm_action: Option<ConfirmAction>,
    pub(crate) bypass_close_confirm: bool,
    pub(crate) manual_url: String,
    pub(crate) selected_base_url: String,
    pub(crate) pair_code: String,
    pub(crate) host_pairing: Option<PairStartInfo>,
    pub(crate) connect_rx: Option<mpsc::Receiver<ConnectOutcome>>,
    pub(crate) firewall_rx: Option<mpsc::Receiver<crate::firewall_fix::ProbeOutcome>>,
    pub(crate) firewall_busy: bool,
    pub(crate) firewall_probe_started: bool,
    pub(crate) firewall_probe: Option<crate::firewall_fix::Probe>,
    pub(crate) firewall_error: Option<String>,
    /// Developer-only `--showcase`: render the shared-ui showcase screen.
    pub(crate) showcase: bool,
    pub(crate) showcase_ui: shared_ui::showcase::Showcase,
    /// Session-only (not persisted): sidebar collapsed by the user.
    pub(crate) sidebar_open: bool,
    /// Current appearance; persisted spelling lives in `settings.theme`.
    pub(crate) theme: shared_ui::theme::Theme,
    /// Set by the Settings screen; applied (palette install + zoom) at the
    /// top of the next frame, the only place visuals may change.
    pub(crate) theme_dirty: bool,
    /// Product fonts installed on the first frame (Stride pattern:
    /// reading fonts before the first run panics).
    pub(crate) fonts_applied: bool,
}

impl NotesApp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        rt: Runtime,
        config: ProductConfig,
        data_dir: PathBuf,
        mut settings: Settings,
        persist_settings: bool,
        initial_role: Option<Role>,
        initial_url: String,
        label: String,
    ) -> anyhow::Result<Self> {
        if let Some(role) = initial_role {
            settings.role = Some(role);
        }
        let phase = if initial_role.is_some() {
            Phase::Running
        } else {
            Phase::Picker
        };
        let (connection, status) = match initial_role {
            Some(Role::Client) if initial_url.is_empty() => (
                ConnectionState::disconnected("no host selected"),
                "Choose a host computer in Network to begin.".to_string(),
            ),
            Some(Role::Client) => (
                ConnectionState::Discovered {
                    base_url: initial_url.clone(),
                    host_name: "saved host".into(),
                },
                "Connecting to the saved host…".to_string(),
            ),
            _ => (
                ConnectionState::disconnected("not set up yet"),
                "Welcome — choose how to use this computer.".to_string(),
            ),
        };
        let selected_base_url = if initial_role == Some(Role::Client) {
            initial_url.clone()
        } else {
            String::new()
        };
        let token_store = default_token_store(&config.lan.app_id, &data_dir);
        let device_id = crate::background::device_id_for(&data_dir);
        let theme = settings.theme();
        let mut app = Self {
            rt,
            config,
            data_dir,
            persist_settings,
            settings,
            phase,
            is_host: false,
            is_standalone: false,
            device_id,
            device_name: label,
            token_store,
            local_state: None,
            pairing: None,
            host_db: None,
            _advertiser: None,
            server_handle: None,
            adapter: None,
            current_user: None,
            session_token: None,
            auth_needs_setup: None,
            login_username: String::new(),
            login_credential: String::new(),
            login_error: String::new(),
            login_users: Vec::new(),
            login_users_tried: false,
            change_current: String::new(),
            change_new: String::new(),
            connection,
            screen: Screen::Dashboard,
            status,
            clinic: ClinicUi {
                p_sex: "F".to_string(),
                appt_date: chrono::Local::now().format("%Y-%m-%d").to_string(),
                s_expiry: format!("{}-12-31", chrono::Local::now().format("%Y")),
                pay_method: "CASH".to_string(),
                d_primary: true,
                lab_priority: "ROUTINE".to_string(),
                lab_c_priority: "ROUTINE".to_string(),
                lab_sample_condition: "ACCEPTABLE".to_string(),
                lt_type: "NUMERIC".to_string(),
                lt_specimen: "Blood".to_string(),
                staff_status: "ACTIVE".to_string(),
                staff_status_filter: "ALL".to_string(),
                payroll_period: chrono::Local::now().format("%Y-%m").to_string(),
                user_role: "NONE".to_string(),
                ..Default::default()
            },
            needs_refresh: false,
            hosts: Vec::new(),
            browser: None,
            refresh_rx: None,
            last_poll_at: None,
            poll_failures: 0,
            last_contact_at: None,
            last_device_check: None,
            device_ids_seen: None,
            connect_failures: 0,
            next_connect_retry: None,
            host_lan_ip: None,
            host_port: None,
            confirm_action: None,
            bypass_close_confirm: false,
            manual_url: initial_url,
            selected_base_url,
            pair_code: String::new(),
            host_pairing: None,
            connect_rx: None,
            firewall_rx: None,
            firewall_busy: false,
            firewall_probe_started: false,
            firewall_probe: None,
            firewall_error: None,
            showcase: false,
            showcase_ui: shared_ui::showcase::Showcase::default()
                .with_chart_colors(crate::theme::CHART_ORANGE, crate::theme::CHART_GREY),
            sidebar_open: true,
            theme,
            theme_dirty: false,
            fonts_applied: false,
        };
        // A known role must be fully started before the window opens,
        // so bind/startup failures get a dialog instead of a flash-close.
        match initial_role {
            Some(Role::Host) => {
                app.enter_host().map_err(|e| anyhow::anyhow!("{e}"))?;
                app.status = "Host ready. Open Network to pair another computer.".into();
            }
            Some(Role::Standalone) => {
                app.enter_standalone().map_err(|e| anyhow::anyhow!("{e}"))?;
                app.status = "Standalone — clinic data is only on this computer.".into();
            }
            Some(Role::Client) => app.attempt_saved_connection(),
            None => {}
        }
        Ok(app)
    }

    pub fn load_clinic(&mut self) {
        if self.current_user.is_none() {
            // Login screen owns the UI until signed in; no data calls
            // (and no background polling side effects) before that.
            self.needs_refresh = false;
            return;
        }
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        self.needs_refresh = false;
        let search = self.clinic.patient_search.clone();
        let mut error: Option<String> = None;
        match adapter.list_patients(&self.rt, Some(&search)) {
            Ok(patients) => self.clinic.patients = patients,
            Err(message) => error = Some(message),
        }
        match adapter.list_queue(&self.rt) {
            Ok(queue) => self.clinic.queue = queue,
            Err(message) => {
                error.get_or_insert(message);
            }
        }
        match adapter.list_appointments(&self.rt) {
            Ok(appointments) => self.clinic.appointments = appointments,
            Err(message) => {
                error.get_or_insert(message);
            }
        }
        match adapter.dashboard(&self.rt) {
            Ok(summary) => self.clinic.dashboard = Some(summary),
            Err(message) => {
                error.get_or_insert(message);
            }
        }
        match adapter.list_medicines(&self.rt) {
            Ok(medicines) => self.clinic.medicines = medicines,
            Err(message) => {
                error.get_or_insert(message);
            }
        }
        match adapter.list_pending_prescriptions(&self.rt) {
            Ok(rx) => self.clinic.pending_rx = rx,
            Err(message) => {
                error.get_or_insert(message);
            }
        }
        match adapter.list_invoices(&self.rt) {
            Ok(invoices) => self.clinic.invoices = invoices,
            Err(message) => {
                error.get_or_insert(message);
            }
        }
        match adapter.list_accounts(&self.rt) {
            Ok(accounts) => self.clinic.accounts = accounts,
            Err(message) => {
                error.get_or_insert(message);
            }
        }
        match adapter.list_staff(&self.rt) {
            Ok(staff) => self.clinic.staff = staff,
            Err(message) => {
                error.get_or_insert(message);
            }
        }
        match adapter.list_payroll_runs(&self.rt) {
            Ok(runs) => self.clinic.payroll_runs = runs,
            Err(message) => {
                error.get_or_insert(message);
            }
        }
        if self
            .current_user
            .as_ref()
            .is_some_and(|u| app_core::domain::users::role_can(&u.role, "users"))
        {
            match adapter.list_users(&self.rt) {
                Ok(users) => self.clinic.app_users = users,
                Err(message) => {
                    error.get_or_insert(message);
                }
            }
        }
        if let Some(run_id) = self.clinic.selected_payroll_run_id {
            match adapter.get_payroll_run(&self.rt, run_id) {
                Ok(detail) => self.clinic.payroll_run_items = detail.items,
                Err(message) => {
                    error.get_or_insert(message);
                }
            }
        }
        match adapter.list_lab_tests(&self.rt) {
            Ok(tests) => self.clinic.lab_tests = tests,
            Err(message) => {
                error.get_or_insert(message);
            }
        }
        if self
            .current_user
            .as_ref()
            .is_some_and(|u| app_core::domain::users::role_can(&u.role, "consultation"))
        {
            match adapter.list_diagnosis_catalogue(&self.rt) {
                Ok(entries) => self.clinic.diagnosis_catalogue = entries,
                Err(message) => {
                    error.get_or_insert(message);
                }
            }
        }
        match adapter.list_lab_orders(&self.rt, Some("PENDING")) {
            Ok(orders) => self.clinic.lab_orders = orders,
            Err(message) => {
                error.get_or_insert(message);
            }
        }
        match error {
            None => {
                self.poll_failures = 0;
                self.last_poll_at = Some(Instant::now());
                self.last_contact_at = Some(Instant::now());
            }
            Some(message) => {
                self.status = format!("Could not load clinic data: {message}");
                if message.to_lowercase().contains("session expired") {
                    self.current_user = None;
                    self.session_token = None;
                    if let Some(adapter) = self.adapter.clone() {
                        self.adapter = Some(adapter.signed_out());
                    }
                    self.status = "Session expired — please log in again.".to_string();
                } else if message.to_lowercase().contains("unauthorized") {
                    self.connection = ConnectionState::disconnected("pairing rejected by host");
                    self.adapter = None;
                }
            }
        }
    }

    /// Reload the open encounter detail after any consultation action.
    pub(crate) fn reload_encounter(&mut self) {
        let (Some(adapter), Some(id)) = (self.adapter.clone(), self.clinic.selected_encounter_id)
        else {
            return;
        };
        match adapter.encounter_detail(&self.rt, id) {
            Ok(detail) => {
                let patient_id = detail.patient.id;
                self.clinic.encounter_detail = Some(detail);
                // Storyboard context: this patient's other visits.
                if let Ok(encounters) = adapter.list_patient_encounters(&self.rt, patient_id) {
                    self.clinic.patient_encounters = encounters;
                }
            }
            Err(message) => self.status = format!("Could not load encounter: {message}"),
        }
    }
}

impl eframe::App for NotesApp {
    // egui 0.36 hands the app a root `Ui`; panels nest inside it
    // top, bottom, then central (the stride ui-shell pattern).
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let close_requested = ui.ctx().input(|i| i.viewport().close_requested());
        if close_requested
            && self.is_host
            && !self.bypass_close_confirm
            && self.confirm_action.is_none()
        {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.confirm_action = Some(ConfirmAction::CloseWindow);
        }
        if !self.fonts_applied {
            crate::theme::install_fonts(ui.ctx());
            self.fonts_applied = true;
        }
        self.tick_background();
        self.poll_connect_outcome();
        self.poll_firewall();
        if self.theme_dirty {
            crate::theme::apply(ui.ctx(), self.settings.zoom(), self.theme);
            // Palette install resets fonts to the kit stack; re-lead
            // with the product typeface (Stride pattern).
            crate::theme::install_fonts(ui.ctx());
            self.theme_dirty = false;
        }
        if self.showcase {
            self.show_showcase(ui);
            return;
        }
        if self.needs_refresh {
            self.load_clinic();
        }
        match self.phase {
            // Picker has no chrome: just the workspace inset.
            Phase::Picker => {
                shared_ui::shell::workspace(ui, |ui| self.show_picker(ui));
            }
            Phase::Running => {
                if self.current_user.as_ref().is_some_and(|u| u.must_change) {
                    shared_ui::shell::workspace(ui, |ui| self.show_change_credential(ui));
                } else if self.adapter.is_some() && self.current_user.is_none() {
                    // Signed-out gate: login (or first-admin setup) owns
                    // the workspace until a user signs in.
                    shared_ui::shell::workspace(ui, |ui| self.show_login(ui));
                } else {
                    self.show_shell(ui);
                }
            }
        }
        self.show_confirm_dialog(ui);
        let repaint_every = if self.browser.is_some() {
            std::time::Duration::from_millis(500)
        } else {
            std::time::Duration::from_secs(1)
        };
        if self.browser.is_some()
            || self.refresh_rx.is_some()
            || self.connect_rx.is_some()
            || self.firewall_busy
            || (self.phase == Phase::Running && self.adapter.is_some())
        {
            ui.ctx().request_repaint_after(repaint_every);
        }
    }
}
