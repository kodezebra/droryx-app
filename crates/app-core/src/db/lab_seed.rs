//! One-time catalogue seeding from `domain::lab_catalog`.
//! Deterministic UUIDs + `INSERT OR IGNORE` make re-runs (every
//! startup, every upgraded database) exact no-ops.

use crate::db::lab_repo;
use crate::domain::lab_catalog::{SEED_PANELS, SEED_TESTS};
use crate::domain::laboratory::LabTest;
use crate::error::Result;
use chrono::Utc;
use rusqlite::Connection;
use uuid::Uuid;

fn seed_uuid(index: usize) -> Uuid {
    Uuid::parse_str(&format!("00000000-0000-4000-8000-{:012}", index + 1))
        .expect("seed uuid format")
}

pub fn seed_catalogue(conn: &Connection) -> Result<()> {
    let existing: i64 = conn.query_row(
        "SELECT COUNT(*) FROM lab_tests WHERE is_seeded = 1",
        [],
        |row| row.get(0),
    )?;
    if existing > 0 {
        return Ok(());
    }
    let now = Utc::now();
    for (i, seed) in SEED_TESTS.iter().enumerate() {
        let test = LabTest {
            id: seed_uuid(i),
            local_code: seed.code.to_string(),
            display_name: seed.name.to_string(),
            synonyms: seed.synonyms.map(str::to_string),
            category: seed.category.to_string(),
            specimen_type: seed.specimen.to_string(),
            tube_type: seed.tube.map(str::to_string),
            loinc_code: seed.loinc.map(str::to_string),
            value_type: seed.value_type.to_string(),
            unit: seed.unit.map(str::to_string),
            ref_low: seed.ref_low,
            ref_high: seed.ref_high,
            ref_text: seed.ref_text.map(str::to_string),
            critical_low: seed.critical_low,
            critical_high: seed.critical_high,
            allowed_values: seed.allowed.iter().map(|s| s.to_string()).collect(),
            normal_values: seed.normal.iter().map(|s| s.to_string()).collect(),
            plain_explanation: seed
                .explanation
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string),
            price_ugx: 0,
            is_panel: seed.value_type == "PANEL",
            is_active: true,
            is_seeded: true,
            created_at: now,
        };
        lab_repo::insert_test(conn, &test)?;
    }
    for (panel_code, component_codes) in SEED_PANELS {
        let Some(panel) = lab_repo::get_test_by_code(conn, panel_code)? else {
            continue;
        };
        let mut components = Vec::new();
        for code in *component_codes {
            if let Some(comp) = lab_repo::get_test_by_code(conn, code)? {
                components.push(comp);
            }
        }
        lab_repo::insert_panel_items(conn, panel.id, &components)?;
    }
    Ok(())
}
