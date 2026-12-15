use lan_net::LanConfig;
use std::path::{Path, PathBuf};

/// DrOryx product identity: app id, discovery name, port, db file.
/// Everything product-shaped is set here; the `notes` modules are the
/// example domain a real product replaces.
#[derive(Clone, Debug)]
pub struct ProductConfig {
    pub lan: LanConfig,
    pub db_name: String,
}

impl ProductConfig {
    /// DrOryx identity. App id and service type isolate its tokens and
    /// discovery from other products on the same LAN.
    pub fn droryx() -> Self {
        Self {
            lan: LanConfig::new("com.droryx.app", "DrOryx", "_droryx._tcp"),
            db_name: "droryx.db".to_string(),
        }
    }

    pub fn db_path(&self, data_dir: &Path) -> PathBuf {
        data_dir.join(&self.db_name)
    }

    pub fn bind_addr(&self) -> std::net::SocketAddr {
        format!("0.0.0.0:{}", self.lan.port)
            .parse()
            .expect("valid bind address")
    }
}

/// Platform data dir for DrOryx (`%APPDATA%`, `~/Library/…`, `~/.local/share/…`).
pub fn default_data_dir() -> PathBuf {
    let base = dirs::data_dir()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    base.join("droryx")
}
