//! Clinic UI state: cached server data plus form contents for every
//! workspace. Kept out of `app.rs` so the app struct stays wiring-only.

use app_core::domain::accounts::AccountSummary;
use app_core::domain::billing::{Invoice, InvoiceDetail};
use app_core::domain::clinical::{
    Appointment, DashboardSummary, Encounter, EncounterDetail, QueueEntryView,
};
use app_core::domain::diagnosis_catalog::DiagnosisCatalogueEntry;
use app_core::domain::laboratory::{LabOrderView, LabResult, LabTest};
use app_core::domain::patients::Patient;
use app_core::domain::payroll::{PayrollItem, PayrollPreview, PayrollRun};
use app_core::domain::pharmacy::{MedicineStock, PrescriptionItemInput, PrescriptionView};
use app_core::domain::staff::StaffMember;
use app_core::domain::users::AppUser;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum PharmacyTab {
    #[default]
    Stock,
    AddMedicine,
    ReceiveStock,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum LaboratoryTab {
    #[default]
    Worklist,
    NewOrder,
    Catalogue,
    PatientResults,
}

#[derive(Default)]
pub struct ClinicUi {
    pub pharmacy_tab: PharmacyTab,
    // Cached server data (refreshed by `load_clinic` / background poll).
    pub patients: Vec<Patient>,
    pub patient_search: String,
    pub queue: Vec<QueueEntryView>,
    pub appointments: Vec<Appointment>,
    pub dashboard: Option<DashboardSummary>,
    pub medicines: Vec<MedicineStock>,
    pub pending_rx: Vec<PrescriptionView>,
    pub invoices: Vec<Invoice>,
    pub accounts: Vec<AccountSummary>,
    pub selected_account_id: Option<Uuid>,
    pub editing_account_id: Option<Uuid>,
    pub account_invoices: Vec<InvoiceDetail>,

    // Staff directory (simple HR): cached list, filters, form.
    pub staff: Vec<StaffMember>,
    pub selected_staff_id: Option<Uuid>,
    pub editing_staff_id: Option<Uuid>,
    pub staff_filter: String,
    pub staff_status_filter: String,
    pub staff_name: String,
    pub staff_phone: String,
    pub staff_job_title: String,
    pub staff_status: String,
    pub staff_start_date: String,
    pub staff_salary: String,

    // Payroll: month being previewed/run, past runs, open run detail.
    pub payroll_period: String,
    pub payroll_preview: Option<PayrollPreview>,
    pub payroll_runs: Vec<PayrollRun>,
    pub selected_payroll_run_id: Option<Uuid>,
    pub payroll_run_items: Vec<PayrollItem>,

    // Users admin screen: cached users, filters, create/reset forms.
    pub app_users: Vec<AppUser>,
    pub selected_user_id: Option<Uuid>,
    pub user_filter: String,
    pub user_staff_id: Option<Uuid>,
    pub user_username: String,
    pub user_role: String,
    pub user_credential: String,
    pub user_reset_credential: String,

    pub selected_queue_id: Option<Uuid>,
    pub selected_patient: Option<Patient>,
    pub patient_encounters: Vec<Encounter>,
    pub selected_encounter_id: Option<Uuid>,
    pub encounter_detail: Option<EncounterDetail>,
    pub selected_invoice: Option<InvoiceDetail>,

    // Patient registration form.
    pub p_first: String,
    pub p_middle: String,
    pub p_last: String,
    pub p_sex: String,
    pub p_dob: String,
    pub p_phone: String,
    pub p_address: String,
    pub p_next_kin: String,
    pub p_next_phone: String,
    pub p_allergies: String,
    pub p_blood: String,
    pub p_chronic: String,
    pub p_billing_account: Option<Uuid>,

    // Appointment form (for the selected patient).
    pub appt_date: String,
    pub appt_time: String,
    pub appt_reason: String,

    // Vitals form (strings; parsed on submit).
    pub v_temp: String,
    pub v_bp_sys: String,
    pub v_bp_dia: String,
    pub v_pulse: String,
    pub v_rr: String,
    pub v_spo2: String,
    pub v_weight: String,
    pub v_height: String,
    pub v_glucose: String,
    pub v_pain: String,

    // SOAP note form.
    pub n_subjective: String,
    pub n_objective: String,
    pub n_assessment: String,
    pub n_plan: String,

    // Diagnosis form + cached catalogue (loaded once; searched
    // client-side while consulting).
    pub diagnosis_catalogue: Vec<DiagnosisCatalogueEntry>,
    pub d_query: String,
    pub d_code: String,
    pub d_description: String,
    pub d_primary: bool,
    pub d_catalogue_id: Option<Uuid>,
    pub d_category: String,
    pub d_save_catalogue: bool,

    // Prescription form.
    pub rx_search: String,
    pub rx_medicine_id: Option<Uuid>,
    pub rx_dose: String,
    pub rx_route: String,
    pub rx_frequency: String,
    pub rx_duration: String,
    pub rx_qty: String,
    pub rx_instructions: String,
    pub rx_items: Vec<PrescriptionItemInput>,

    // Medicine catalogue form.
    pub m_search: String,
    pub m_code: String,
    pub m_name: String,
    pub m_generic: String,
    pub m_strength: String,
    pub m_form: String,
    pub m_unit: String,

    // Receive-stock form.
    pub s_search: String,
    pub s_medicine_id: Option<Uuid>,
    pub s_batch: String,
    pub s_expiry: String,
    pub s_purchase: String,
    pub s_selling: String,
    pub s_quantity: String,

    // Payment form.
    pub pay_amount: String,
    pub pay_method: String,
    pub pay_reference: String,
    /// Set when a payment is submitted; cleared on success so a retry
    /// of the same click cannot double-pay, but a new entry gets a new key.
    pub pay_idempotency_key: Option<String>,
    pub pay_key_amount: String,
    /// Synced from the open invoice (discount / due date / company).
    pub pay_discount: String,
    pub pay_discount_reason: String,
    pub pay_due_date: String,
    pub pay_bill_account: Option<Uuid>,
    /// ""/"ALL" | UNPAID | PARTIALLY_PAID | PAID | OVERDUE.
    pub invoice_status_filter: String,

    // Company account form + lump-sum payment + statement range.
    pub acct_filter: String,
    pub acct_name: String,
    pub acct_type: String,
    pub acct_contact: String,
    pub acct_phone: String,
    pub acct_terms: String,
    pub acct_terms_days: String,
    pub acct_notes: String,
    pub acct_active: String,
    pub acct_pay_amount: String,
    pub acct_pay_method: String,
    pub acct_pay_reference: String,
    pub acct_pay_idempotency_key: Option<String>,
    pub acct_pay_key_sig: String,
    pub stmt_from: String,
    pub stmt_to: String,

    // Laboratory workspace + consultation lab section.
    pub laboratory_tab: LaboratoryTab,
    pub lab_tests: Vec<LabTest>,
    pub lab_orders: Vec<LabOrderView>,
    pub selected_lab_order: Option<LabOrderView>,
    pub lab_filter: String,
    pub lab_patient_search: String,
    pub lab_patient_id: Option<Uuid>,
    pub lab_search: String,
    pub lab_test_ids: Vec<Uuid>,
    pub lab_priority: String,
    pub lab_reason: String,
    pub lab_sample_specimen: String,
    pub lab_sample_tube: String,
    pub lab_sample_condition: String,
    pub lab_result_inputs: HashMap<Uuid, String>,
    pub lab_verify_comment: String,
    pub lab_critical_notified: String,
    pub lab_amend_result_id: Option<Uuid>,
    pub lab_amend_value: String,
    pub lab_amend_reason: String,
    pub lab_patient_results: Vec<LabResult>,
    pub lab_results_patient_id: Option<Uuid>,
    pub lab_patient_explains: bool,
    pub lab_trend_test_id: Option<Uuid>,
    // Consultation lab order picker.
    pub lab_c_search: String,
    pub lab_c_test_ids: Vec<Uuid>,
    pub lab_c_priority: String,
    pub lab_c_reason: String,
    // Catalogue (create-test) form; when lt_editing_id is set the
    // same form edits that test instead of creating a new one.
    pub lt_editing_id: Option<Uuid>,
    pub lt_editing_label: String,
    pub lt_filter: String,
    pub lt_name: String,
    pub lt_synonyms: String,
    pub lt_category: String,
    pub lt_specimen: String,
    pub lt_tube: String,
    pub lt_type: String,
    pub lt_unit: String,
    pub lt_ref_low: String,
    pub lt_ref_high: String,
    pub lt_ref_text: String,
    pub lt_price: String,
    pub lt_loinc: String,
    pub lt_explanation: String,
    pub lt_quick_comments: String,
    pub lt_allowed: String,
    pub lt_normal: String,
    pub lt_panel_ids: Vec<Uuid>,

    // Local list filters (instant, client-side).
    pub queue_filter: String,
    pub invoice_filter: String,
    pub stock_filter: String,

    // Calendar popup state per date field.
    pub dob_picker: crate::components::date_picker::DateFieldState,
    pub appt_picker: crate::components::date_picker::DateFieldState,
    pub expiry_picker: crate::components::date_picker::DateFieldState,
    pub pay_due_picker: crate::components::date_picker::DateFieldState,
    pub stmt_from_picker: crate::components::date_picker::DateFieldState,
    pub stmt_to_picker: crate::components::date_picker::DateFieldState,
    pub appt_time_picker: crate::components::time_picker::TimeFieldState,
}

impl ClinicUi {
    pub fn clear_vitals_form(&mut self) {
        self.v_temp.clear();
        self.v_bp_sys.clear();
        self.v_bp_dia.clear();
        self.v_pulse.clear();
        self.v_rr.clear();
        self.v_spo2.clear();
        self.v_weight.clear();
        self.v_height.clear();
        self.v_glucose.clear();
        self.v_pain.clear();
    }

    pub fn clear_note_form(&mut self) {
        self.n_subjective.clear();
        self.n_objective.clear();
        self.n_assessment.clear();
        self.n_plan.clear();
    }
}

/// Parse an optional numeric form field (`"37.5"` -> `Some(37.5)`).
pub fn parse_opt_f64(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        trimmed.parse().ok()
    }
}

pub fn parse_opt_i64(text: &str) -> Option<i64> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        trimmed.parse().ok()
    }
}
