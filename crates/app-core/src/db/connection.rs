use crate::error::Result;
use rusqlite::Connection;
use std::path::Path;

/// Open the host database with the settings every product here needs:
/// WAL for concurrent readers, a busy timeout for local write contention.
pub fn open(path: &Path) -> Result<Connection> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "busy_timeout", 5000)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    Ok(conn)
}

/// Product schema + the shared `lan-net` device registry.
/// Migrations are versioned files applied in order; every statement is
/// `IF NOT EXISTS`, so re-running on an existing database is a no-op
/// upgrade. (Databases created by the starter keep their now-unused
/// `notes` table; it is simply no longer created or read.)
pub fn init_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(include_str!("migrations/0002_settings_counters.sql"))?;
    conn.execute_batch(include_str!("migrations/0003_patients.sql"))?;
    conn.execute_batch(include_str!("migrations/0004_visits.sql"))?;
    conn.execute_batch(include_str!("migrations/0005_pharmacy.sql"))?;
    conn.execute_batch(include_str!("migrations/0006_billing.sql"))?;
    conn.execute_batch(include_str!("migrations/0007_audit.sql"))?;
    lan_net::registry::init_devices(conn)?;
    Ok(())
}
