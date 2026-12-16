use serde::{Deserialize, Serialize};

/// Wire-protocol version. Independent of crate/product versions:
/// clients and hosts must agree on this to talk.
pub const PROTOCOL_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HealthInfo {
    pub app_id: String,
    pub display_name: String,
    pub protocol_version: u32,
    pub host_id: String,
    pub host_name: String,
    pub app_version: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PairRequest {
    pub code: String,
    pub device_id: String,
    pub device_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PairResponse {
    pub device_id: String,
    pub token: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeviceView {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub last_seen_at: Option<String>,
    pub revoked: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ErrorBody {
    pub error: String,
}

impl ErrorBody {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            error: message.into(),
        }
    }
}

/// Host self-description for the local console (`/ui`) and for UI
/// processes deciding whether a loopback host is already running
/// and in which mode. Device *names* are only populated for
/// loopback callers; LAN callers get counts only.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatusInfo {
    pub app_id: String,
    pub host_id: String,
    pub host_name: String,
    pub app_version: String,
    pub protocol_version: u32,
    pub started_at: String,
    pub uptime_secs: u64,
    pub listen_addr: Option<String>,
    pub loopback_only: bool,
    pub paired_count: usize,
    pub active_count: usize,
    pub devices: Vec<DeviceView>,
}

/// Response of loopback-only admin actions (backup, shutdown).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AdminActionResponse {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OkResponse {
    pub ok: bool,
}

impl OkResponse {
    pub fn yes() -> Self {
        Self { ok: true }
    }
}
