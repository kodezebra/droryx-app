//! Role transitions: picker choices, startup, and role switching.
//! The picker and Network screen call these; they own all the
//! start/stop-server bookkeeping so screens stay declarative.

use crate::adapter::ClinicAdapter;
use crate::app::{NotesApp, Phase, Screen};
use crate::background::retry_delay;
use crate::settings::Role;
use lan_net::discovery;
use lan_net::protocol::{AdminActionResponse, StatusInfo};
use lan_net::{ConnectionState, LanClient};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

pub(crate) struct ConnectOutcome {
    pub client: Option<LanClient>,
    pub host_name: String,
    pub host_id: String,
    pub device_id: String,
    pub error: String,
}

impl NotesApp {
    pub(crate) fn save_settings(&mut self) {
        if !self.persist_settings {
            return;
        }
        if let Err(e) = self.settings.save(&self.data_dir) {
            tracing::warn!("could not save settings: {e}");
        }
    }

    fn local_host_name(&self) -> String {
        let name = self.device_name.trim();
        if name.is_empty() {
            discovery::local_host_name()
        } else {
            name.to_string()
        }
    }

    /// Candidate loopback URLs for the local host process: the
    /// configured port first, then the port recorded in
    /// `host-addr.txt` (the host falls back to a free port when
    /// the configured one is taken).
    fn local_base_urls(&self) -> Vec<String> {
        let mut urls = vec![format!("http://127.0.0.1:{}", self.config.lan.port)];
        if let Ok(text) = std::fs::read_to_string(self.data_dir.join("host-addr.txt")) {
            if let Some(port) = text.trim().rsplit(':').next() {
                let url = format!("http://127.0.0.1:{port}");
                if !urls.contains(&url) {
                    urls.push(url);
                }
            }
        }
        urls
    }

    fn probe_local_status(&self, base_url: &str) -> Option<StatusInfo> {
        let client = LanClient::new(base_url.to_string()).ok()?;
        self.rt.block_on(async move {
            tokio::time::timeout(
                Duration::from_secs(2),
                client.get_json::<StatusInfo>("/api/v1/status"),
            )
            .await
            .ok()
            .and_then(Result::ok)
        })
    }

    fn probe_any_local_host(&self) -> Option<(String, StatusInfo)> {
        for base in self.local_base_urls() {
            if let Some(status) = self.probe_local_status(&base) {
                return Some((base, status));
            }
        }
        None
    }

    fn shutdown_local_host(&self, base_url: &str) {
        if let Ok(client) = LanClient::new(base_url.to_string()) {
            self.rt.block_on(async move {
                let _ = client
                    .post_json::<AdminActionResponse, _>("/api/v1/admin/shutdown", &(), None)
                    .await;
            });
        }
        // Wait (briefly) for the port to go quiet so a respawn in
        // the other mode binds the configured port cleanly.
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while std::time::Instant::now() < deadline && self.probe_local_status(base_url).is_some() {
            std::thread::sleep(Duration::from_millis(150));
        }
    }

    fn host_exe_path(&self) -> Option<PathBuf> {
        let exe_name = if cfg!(windows) {
            "droryx-host.exe"
        } else {
            "droryx-host"
        };
        let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
        let candidate = dir.join(exe_name);
        candidate.exists().then_some(candidate)
    }

    fn spawn_local_host(&self, standalone: bool) -> Result<(), String> {
        let exe = self.host_exe_path().ok_or_else(|| {
            "Could not find the server program (droryx-host) next to this app.              In development, build it first: cargo build -p app-host"
                .to_string()
        })?;
        let _ = std::fs::create_dir_all(&self.data_dir);
        let log_path = self.data_dir.join("host.log");
        let stdout_file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .map_err(|e| format!("Could not open host log: {e}"))?;
        let stderr_file = stdout_file
            .try_clone()
            .map_err(|e| format!("Could not open host log: {e}"))?;
        let mut cmd = Command::new(exe);
        cmd.arg("--data-dir")
            .arg(&self.data_dir)
            .arg("--port")
            .arg(self.config.lan.port.to_string())
            .arg("--name")
            .arg(self.local_host_name());
        if standalone {
            cmd.arg("--loopback-only");
        }
        cmd.stdin(Stdio::null())
            .stdout(stdout_file)
            .stderr(stderr_file);
        // Detached: closing this window must never stop the host.
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(windows_sys::Win32::System::Threading::CREATE_NEW_PROCESS_GROUP);
        }
        cmd.spawn()
            .map_err(|e| format!("Could not start the server: {e}"))?;
        Ok(())
    }

    fn wait_for_local_host(&self, standalone: bool) -> Result<(String, StatusInfo), String> {
        let deadline = std::time::Instant::now() + Duration::from_secs(15);
        loop {
            if let Some((base, status)) = self.probe_any_local_host() {
                if status.loopback_only == standalone {
                    return Ok((base, status));
                }
                return Err(
                    "Another DrOryx server is already running on this computer in the                      other mode. Close it via its server page, then try again."
                        .to_string(),
                );
            }
            if std::time::Instant::now() >= deadline {
                return Err(
                    "The server did not start in time. Details are in host.log in the                      data folder."
                        .to_string(),
                );
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    fn ensure_local_host(&self, standalone: bool) -> Result<(String, StatusInfo), String> {
        if let Some((base, status)) = self.probe_any_local_host() {
            if status.loopback_only == standalone {
                return Ok((base, status));
            }
            self.shutdown_local_host(&base);
        }
        self.spawn_local_host(standalone)?;
        self.wait_for_local_host(standalone)
    }

    fn enter_local_role(&mut self, standalone: bool) -> Result<(), String> {
        let (base_url, status) = self.ensure_local_host(standalone)?;
        let client = LanClient::new(base_url.clone()).map_err(|e| e.to_string())?;
        self.adapter = Some(ClinicAdapter::Remote(client));
        self.is_host = !standalone;
        self.is_standalone = standalone;
        self.host_port = status
            .listen_addr
            .as_deref()
            .and_then(|addr| addr.rsplit(':').next())
            .and_then(|port| port.parse().ok());
        self.host_lan_ip = if standalone {
            None
        } else {
            discovery::primary_local_ip().map(|ip| ip.to_string())
        };
        self.connection = ConnectionState::Connected {
            base_url,
            host_name: status.host_name.clone(),
            device_id: "host-local".into(),
        };
        self.settings.role = Some(if standalone {
            Role::Standalone
        } else {
            Role::Host
        });
        self.settings.host_name = status.host_name.clone();
        self.needs_refresh = true;
        Ok(())
    }

    pub(crate) fn enter_host(&mut self) -> Result<(), String> {
        self.enter_local_role(false)
    }

    pub(crate) fn enter_standalone(&mut self) -> Result<(), String> {
        self.enter_local_role(true)
    }

    /// Ask the local host process to stop (role switch away from
    /// host/standalone). Best-effort: a dead probe is fine.
    fn stop_local_host(&self) {
        if let Some((base, _)) = self.probe_any_local_host() {
            self.shutdown_local_host(&base);
        }
    }

    pub(crate) fn disconnect_from_host(&mut self) {
        if let Some(host_id) = self.settings.last_host_id.clone() {
            let _ = self.token_store.delete(&host_id);
        }
        self.settings.last_host_id = None;
        self.settings.last_base_url = None;
        self.selected_base_url.clear();
        self.adapter = None;
        self.connect_failures = 0;
        self.next_connect_retry = None;
        self.connection = ConnectionState::disconnected("not connected");
        self.status = "Disconnected. Find the host again in Network.".into();
        self.save_settings();
    }

    pub(crate) fn back_to_picker(&mut self) {
        self.stop_local_host();
        self.adapter = None;
        self.current_user = None;
        self.session_token = None;
        self.host_port = None;
        self.is_host = false;
        self.is_standalone = false;
        self.settings.role = None;
        self.save_settings();
        self.phase = Phase::Picker;
        self.connection = ConnectionState::disconnected("not set up yet");
        self.status = "Choose how to use this computer.".into();
    }

    pub(crate) fn choose_host(&mut self) {
        match self.enter_host() {
            Ok(()) => {
                self.save_settings();
                self.phase = Phase::Running;
                self.screen = Screen::Dashboard;
                self.status = "This computer is now the host. Open Network to pair others.".into();
            }
            Err(e) => {
                self.status = e;
            }
        }
    }

    pub(crate) fn choose_standalone(&mut self) {
        match self.enter_standalone() {
            Ok(()) => {
                self.save_settings();
                self.phase = Phase::Running;
                self.screen = Screen::Dashboard;
                self.status = "Standalone — clinic data stays on this computer.".into();
            }
            Err(e) => {
                self.status = e;
            }
        }
    }

    /// Background reconnect to the saved host (saved role/token).
    /// Runs on a worker thread so the window never freezes on a
    /// dead host; the outcome is polled in `update`.
    pub(crate) fn attempt_saved_connection(&mut self) {
        if self.adapter.is_some() || self.connect_rx.is_some() {
            return;
        }
        let Some(host_id) = self.settings.last_host_id.clone() else {
            return;
        };
        // Prefer the address discovery currently resolves for this
        // host id (DHCP leases change); fall back to the saved URL.
        let base_url = self
            .browser
            .as_ref()
            .and_then(|b| b.find_by_id(&host_id))
            .map(|host| host.base_url)
            .or_else(|| self.settings.last_base_url.clone());
        let Some(base_url) = base_url else {
            return;
        };
        let Ok(Some(token)) = self.token_store.load(&host_id) else {
            return;
        };
        self.selected_base_url = base_url.clone();
        let device_id = self.device_id.clone();
        let (tx, rx) = std::sync::mpsc::channel::<ConnectOutcome>();
        std::thread::spawn(move || {
            let outcome = crate::background::try_saved_connect(base_url, host_id, token, device_id);
            let _ = tx.send(outcome);
        });
        self.connect_rx = Some(rx);
    }

    pub(crate) fn poll_connect_outcome(&mut self) {
        let Some(rx) = &self.connect_rx else {
            return;
        };
        match rx.try_recv() {
            Ok(outcome) => {
                self.connect_rx = None;
                match outcome.client {
                    Some(client) => {
                        self.finish_connect(
                            client,
                            &outcome.host_name,
                            &outcome.host_id,
                            &outcome.device_id,
                        );
                    }
                    None => {
                        self.connection = ConnectionState::disconnected("saved host unreachable");
                        self.status = format!(
                            "Could not reach the saved host: {}. Will keep trying.",
                            outcome.error
                        );
                        if outcome.error.to_lowercase().contains("unauthorized") {
                            // Revoked token: retrying with it loops forever.
                            self.next_connect_retry = None;
                        } else {
                            self.connect_failures += 1;
                            self.next_connect_retry = Some(
                                std::time::Instant::now() + retry_delay(self.connect_failures),
                            );
                        }
                        if self.phase == Phase::Running && self.screen == Screen::Dashboard {
                            self.screen = Screen::Network;
                        }
                    }
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.connect_rx = None;
            }
        }
    }
}
