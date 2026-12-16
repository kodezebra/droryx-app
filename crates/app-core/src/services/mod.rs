pub mod accounts_service;
pub mod billing_service;
pub mod clinical_service;
pub mod dispensing;
pub mod lab_results;
pub mod lab_service;
pub mod patients_service;
pub mod payroll_service;
pub mod pharmacy_service;
pub mod staff_service;
pub mod users_service;
pub mod visits_service;

use rusqlite::Connection;
use std::sync::{Arc, Mutex};

/// All clinic services over the one host database lock.
#[derive(Clone)]
pub struct ClinicServices {
    pub accounts: accounts_service::AccountsService,
    pub patients: patients_service::PatientsService,
    pub visits: visits_service::VisitsService,
    pub clinical: clinical_service::ClinicalService,
    pub pharmacy: pharmacy_service::PharmacyService,
    pub billing: billing_service::BillingService,
    pub laboratory: lab_service::LaboratoryService,
    pub staff: staff_service::StaffService,
    pub payroll: payroll_service::PayrollService,
    pub users: users_service::UsersService,
}

impl ClinicServices {
    pub fn new(db: Arc<Mutex<Connection>>) -> Self {
        Self {
            accounts: accounts_service::AccountsService::new(db.clone()),
            patients: patients_service::PatientsService::new(db.clone()),
            visits: visits_service::VisitsService::new(db.clone()),
            clinical: clinical_service::ClinicalService::new(db.clone()),
            pharmacy: pharmacy_service::PharmacyService::new(db.clone()),
            laboratory: lab_service::LaboratoryService::new(db.clone()),
            staff: staff_service::StaffService::new(db.clone()),
            payroll: payroll_service::PayrollService::new(db.clone()),
            users: users_service::UsersService::new(db.clone()),
            billing: billing_service::BillingService::new(db),
        }
    }
}
