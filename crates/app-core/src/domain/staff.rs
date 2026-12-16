//! Staff directory (simple HR): who works here, in which department,
//! and whether they are currently active. No documents, payroll,
//! scheduling, or leave balances — a person record and its lifecycle
//! status only. Staff are never deleted; leaving sets INACTIVE.

use crate::error::{AppError, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const DEPARTMENTS: [&str; 7] = [
    "ADMIN",
    "RECEPTION",
    "CLINICIAN",
    "NURSE",
    "PHARMACY",
    "BILLING",
    "LABORATORY",
];

pub const STATUSES: [&str; 3] = ["ACTIVE", "ON_LEAVE", "INACTIVE"];

pub const STATUS_ACTIVE: &str = "ACTIVE";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StaffMember {
    pub id: Uuid,
    pub full_name: String,
    pub phone: Option<String>,
    pub department: String,
    pub status: String,
    pub start_date: Option<String>,
    /// Monthly gross salary in whole UGX (0 = not set; payroll skips).
    #[serde(default)]
    pub monthly_gross_ugx: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct StaffInput {
    pub full_name: String,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub department: String,
    /// Empty defaults to ACTIVE on create/update validation.
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub start_date: Option<String>,
    /// Monthly gross salary in whole UGX; 0 = not set.
    #[serde(default)]
    pub monthly_gross_ugx: i64,
}

fn clean(value: &Option<String>, field: &str, max: usize) -> Result<Option<String>> {
    match value {
        None => Ok(None),
        Some(text) => {
            let trimmed = text.trim().to_string();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.chars().count() > max {
                return Err(AppError::validation(format!(
                    "{field} must be at most {max} characters"
                )));
            }
            Ok(Some(trimmed))
        }
    }
}

/// Validate/normalize input (create and full update share it).
pub fn validate(input: &StaffInput) -> Result<StaffInput> {
    let full_name = input.full_name.trim().to_string();
    if full_name.is_empty() {
        return Err(AppError::validation("staff name is required"));
    }
    if full_name.chars().count() > 100 {
        return Err(AppError::validation(
            "staff name must be at most 100 characters",
        ));
    }
    let department = input.department.trim().to_uppercase();
    if department.is_empty() {
        return Err(AppError::validation("department is required"));
    }
    if !DEPARTMENTS.contains(&department.as_str()) {
        return Err(AppError::validation(format!(
            "department must be one of {}",
            DEPARTMENTS.join(", ")
        )));
    }
    let mut status = input.status.trim().to_uppercase();
    if status.is_empty() {
        status = STATUS_ACTIVE.to_string();
    }
    if !STATUSES.contains(&status.as_str()) {
        return Err(AppError::validation(format!(
            "status must be one of {}",
            STATUSES.join(", ")
        )));
    }
    if input.monthly_gross_ugx < 0 {
        return Err(AppError::validation(
            "monthly gross salary cannot be negative",
        ));
    }
    let start_date = match clean(&input.start_date, "start date", 20)? {
        Some(raw) => Some(crate::domain::dates::normalize_date(&raw).map_err(|_| {
            AppError::validation("start date must be a valid date (e.g. 2026-01-15 or 15/01/2026)")
        })?),
        None => None,
    };
    Ok(StaffInput {
        full_name,
        phone: clean(&input.phone, "phone", 30)?,
        department,
        status,
        start_date,
        monthly_gross_ugx: input.monthly_gross_ugx,
    })
}

/// Human label for a department code (UI lists).
pub fn department_label(department: &str) -> String {
    match department {
        "ADMIN" => "Admin".to_string(),
        "RECEPTION" => "Reception".to_string(),
        "CLINICIAN" => "Clinician".to_string(),
        "NURSE" => "Nurse".to_string(),
        "PHARMACY" => "Pharmacy".to_string(),
        "BILLING" => "Billing".to_string(),
        "LABORATORY" => "Laboratory".to_string(),
        other => other.to_string(),
    }
}

/// Human label for a status code (UI lists).
pub fn status_label(status: &str) -> String {
    match status {
        "ACTIVE" => "Active".to_string(),
        "ON_LEAVE" => "On leave".to_string(),
        "INACTIVE" => "Inactive".to_string(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> StaffInput {
        StaffInput {
            full_name: " Jane Doe ".into(),
            department: "nurse".into(),
            ..Default::default()
        }
    }

    #[test]
    fn minimal_staff_defaults_to_active() {
        let cleaned = validate(&input()).unwrap();
        assert_eq!(cleaned.full_name, "Jane Doe");
        assert_eq!(cleaned.department, "NURSE");
        assert_eq!(cleaned.status, "ACTIVE");
        assert_eq!(cleaned.phone, None);
        assert_eq!(cleaned.start_date, None);
    }

    #[test]
    fn name_and_department_are_required() {
        let mut bad = input();
        bad.full_name = "  ".into();
        assert!(validate(&bad).is_err());
        let mut bad = input();
        bad.department = "  ".into();
        assert!(validate(&bad).is_err());
        let mut bad = input();
        bad.department = "SECURITY".into();
        assert!(validate(&bad).is_err());
    }

    #[test]
    fn bad_status_and_start_date_rejected() {
        let mut bad = input();
        bad.status = "FIRED".into();
        assert!(validate(&bad).is_err());
        let mut bad = input();
        bad.start_date = Some("31/02/2026".into());
        assert!(validate(&bad).is_err());
        let mut ok = input();
        ok.start_date = Some("15/01/2026".into());
        assert_eq!(
            validate(&ok).unwrap().start_date.as_deref(),
            Some("2026-01-15")
        );
    }
}
