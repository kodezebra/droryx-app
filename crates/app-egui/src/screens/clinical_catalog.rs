//! Compact, zero-dependency clinical catalogs and helpers for inline
//! type-ahead chips (modeled on `stride/clinic`'s search-to-chip pattern).
//! All safety checks here are informational nudges only — never hard stops.

pub const SYMPTOMS: &[&str] = &[
    "Fever",
    "Cough",
    "Headache",
    "Sore throat",
    "Chest pain",
    "Abdominal pain",
    "Diarrhoea",
    "Fatigue",
    "Dizziness",
    "Dysuria",
    "Rash",
    "Shortness of breath",
];

pub const ALLERGY_CHIPS: &[&str] = &[
    "Penicillin",
    "Sulfa",
    "NSAIDs",
    "Aspirin",
    "Latex",
    "Eggs",
    "Peanuts",
    "None known",
];

pub const RX_ROUTES: &[&str] = &["PO", "IV", "IM", "Topical"];
pub const RX_FREQUENCIES: &[&str] = &["OD", "BD", "TDS", "QDS", "PRN"];
pub const RX_DURATIONS: &[&str] = &["3 days", "5 days", "7 days", "14 days", "30 days"];

pub const ONSET_CHIPS: &[&str] = &[
    "Onset today",
    "3-day history",
    "1-week history",
    "No red flags reported",
];

pub const EXAM_CHIPS: &[&str] = &[
    "Alert, oriented x3, in no acute distress.",
    "Air entry equal bilaterally; no wheeze or crackles.",
    "S1/S2 regular; no murmurs, rubs, or gallops.",
    "Abdomen soft, non-tender, non-distended; no organomegaly.",
    "No pallor, jaundice, cyanosis, or oedema.",
    "Throat mildly erythematous; no exudates.",
];

pub const ASSESSMENT_CHIPS: &[&str] = &[
    "Working diagnosis:",
    "Differential includes:",
    "Acute, uncomplicated presentation.",
    "Chronic condition, currently stable.",
    "Chronic condition, poorly controlled — adjust management.",
];

/// Generic laboratory report comments (verify box). Per-test pills
/// from the catalogue supplement these contextually; see
/// `LabTest.quick_comments`.
pub const LAB_COMMENT_CHIPS: &[&str] = &[
    "Results reviewed against previous values.",
    "Please correlate clinically.",
    "Repeat sample advised if clinical concern persists.",
    "Result confirmed on repeat testing.",
    "Fasting status not confirmed.",
];

/// Clinician order-reason pills (one-line fields; toggled segments).
pub const LAB_REASON_CHIPS: &[&str] = &[
    "Fever, ?malaria",
    "?anaemia",
    "Abdominal pain",
    "Diarrhoea",
    "?UTI",
    "Diabetes follow-up",
    "Hypertension follow-up",
    "ANC visit",
    "Pre-op",
    "Routine check",
    "On treatment — monitoring",
];

/// Amendment-reason pills (verified-result corrections).
pub const LAB_AMEND_REASON_CHIPS: &[&str] = &[
    "Transcription error corrected",
    "Repeat result",
    "Sample re-run",
    "Clinician requested correction",
];

pub const PLAN_CHIPS: &[&str] = &[
    "Supportive care: adequate rest and oral hydration.",
    "Complete prescribed course; counselled on adherence and side effects.",
    "Review in 7 days (or sooner if symptoms persist).",
    "Safety-netting given: return urgently for fever, dyspnoea, chest pain, or worsening condition.",
    "Recheck BP and review outstanding results at next visit.",
    "Referral advised for specialist evaluation.",
];

// Diagnoses no longer live here: the seeded catalogue is DB-backed
// in `app_core::domain::diagnosis_catalog` (~727 WHO ICD-10 rows,
// loaded into `ClinicUi::diagnosis_catalogue`) and searched with
// `search_diagnosis_entries` below. Clinicians can also save a
// code-less diagnosis straight onto the visit (and optionally into
// that catalogue) from the consultation screen.

/// One draft common-medicine suggestion (identity fields only — no dosing
/// instructions). Rows are proposals for clinician review against the
/// Uganda Clinical Guidelines / WHO EML before production use; see
/// `docs/clinical-sources.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommonMedicine {
    pub code: &'static str,
    pub name: &'static str,
    pub generic_name: &'static str,
    pub strength: &'static str,
    pub dosage_form: &'static str,
    pub unit: &'static str,
    pub drug_class: &'static str,
    pub keywords: &'static str,
}

// (code, name, generic, strength, form, unit, drug_class, keywords)
type CommonMedicineRow = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);
const COMMON_MEDICINE_ROWS: &[CommonMedicineRow] = &[
    (
        "PCM500",
        "Paracetamol",
        "Paracetamol",
        "500mg",
        "Tablet",
        "tablet",
        "Analgesic",
        "panadol acetaminophen fever pain headache",
    ),
    (
        "IBU400",
        "Ibuprofen",
        "Ibuprofen",
        "400mg",
        "Tablet",
        "tablet",
        "NSAID",
        "brufen pain headache inflammation",
    ),
    (
        "DIC50",
        "Diclofenac",
        "Diclofenac",
        "50mg",
        "Tablet",
        "tablet",
        "NSAID",
        "voltaren pain inflammation",
    ),
    (
        "AMX500",
        "Amoxicillin",
        "Amoxicillin",
        "500mg",
        "Capsule",
        "capsule",
        "Penicillin antibiotic",
        "antibiotic infection pneumonia tonsils",
    ),
    (
        "AMP500",
        "Ampicillin",
        "Ampicillin",
        "500mg",
        "Capsule",
        "capsule",
        "Penicillin antibiotic",
        "antibiotic infection",
    ),
    (
        "CLX500",
        "Cloxacillin",
        "Cloxacillin",
        "500mg",
        "Capsule",
        "capsule",
        "Penicillin antibiotic",
        "antibiotic skin infection abscess boil",
    ),
    (
        "ERY250",
        "Erythromycin",
        "Erythromycin",
        "250mg",
        "Tablet",
        "tablet",
        "Macrolide antibiotic",
        "antibiotic infection",
    ),
    (
        "AZM500",
        "Azithromycin",
        "Azithromycin",
        "500mg",
        "Tablet",
        "tablet",
        "Macrolide antibiotic",
        "antibiotic chest infection",
    ),
    (
        "CIP500",
        "Ciprofloxacin",
        "Ciprofloxacin",
        "500mg",
        "Tablet",
        "tablet",
        "Fluoroquinolone antibiotic",
        "antibiotic uti urine typhoid",
    ),
    (
        "MET400",
        "Metronidazole",
        "Metronidazole",
        "400mg",
        "Tablet",
        "tablet",
        "Antibiotic/antiprotozoal",
        "flagyl diarrhoea amoeba wound infection",
    ),
    (
        "COT480",
        "Co-trimoxazole",
        "Co-trimoxazole",
        "480mg",
        "Tablet",
        "tablet",
        "Sulfonamide antibiotic",
        "septrin antibiotic uti infection",
    ),
    (
        "DOX100",
        "Doxycycline",
        "Doxycycline",
        "100mg",
        "Capsule",
        "capsule",
        "Tetracycline antibiotic",
        "antibiotic chest infection typhoid",
    ),
    (
        "AL20120",
        "Artemether-Lumefantrine",
        "Artemether-Lumefantrine",
        "20mg/120mg",
        "Tablet",
        "tablet",
        "Antimalarial",
        "coartem malaria fever",
    ),
    (
        "ART60",
        "Artesunate",
        "Artesunate",
        "60mg",
        "Injection",
        "vial",
        "Antimalarial",
        "severe malaria injection",
    ),
    (
        "ORS",
        "Oral rehydration salts",
        "Oral rehydration salts",
        "",
        "Powder",
        "sachet",
        "Rehydration",
        "ors diarrhoea dehydration rehydration",
    ),
    (
        "FER200",
        "Ferrous sulfate",
        "Ferrous sulfate",
        "200mg",
        "Tablet",
        "tablet",
        "Iron supplement",
        "iron anaemia anemia tired",
    ),
    (
        "FOL5",
        "Folic acid",
        "Folic acid",
        "5mg",
        "Tablet",
        "tablet",
        "Vitamin",
        "folate anaemia pregnancy vitamins",
    ),
    (
        "AML5",
        "Amlodipine",
        "Amlodipine",
        "5mg",
        "Tablet",
        "tablet",
        "Calcium channel blocker",
        "hypertension high bp",
    ),
    (
        "HCT25",
        "Hydrochlorothiazide",
        "Hydrochlorothiazide",
        "25mg",
        "Tablet",
        "tablet",
        "Thiazide diuretic",
        "hypertension high bp",
    ),
    (
        "ENA5",
        "Enalapril",
        "Enalapril",
        "5mg",
        "Tablet",
        "tablet",
        "ACE inhibitor",
        "hypertension high bp",
    ),
    (
        "MTF500",
        "Metformin",
        "Metformin",
        "500mg",
        "Tablet",
        "tablet",
        "Antidiabetic",
        "diabetes sugar",
    ),
    (
        "GLI5",
        "Glibenclamide",
        "Glibenclamide",
        "5mg",
        "Tablet",
        "tablet",
        "Sulfonylurea antidiabetic",
        "diabetes sugar",
    ),
    (
        "OME20",
        "Omeprazole",
        "Omeprazole",
        "20mg",
        "Capsule",
        "capsule",
        "Proton pump inhibitor",
        "gastritis ulcer acid reflux stomach",
    ),
    (
        "SAL100",
        "Salbutamol",
        "Salbutamol",
        "100mcg/actuation",
        "Inhaler",
        "inhaler",
        "Bronchodilator",
        "asthma wheeze ventolin inhaler",
    ),
    (
        "PRE5",
        "Prednisolone",
        "Prednisolone",
        "5mg",
        "Tablet",
        "tablet",
        "Corticosteroid",
        "asthma allergy inflammation steroid",
    ),
    (
        "CET10",
        "Cetirizine",
        "Cetirizine",
        "10mg",
        "Tablet",
        "tablet",
        "Antihistamine",
        "allergy itch rash",
    ),
    (
        "CTR1G",
        "Ceftriaxone",
        "Ceftriaxone",
        "1g",
        "Injection",
        "vial",
        "Cephalosporin antibiotic",
        "antibiotic pneumonia severe infection injection",
    ),
    (
        "TETEYE",
        "Tetracycline eye ointment",
        "Tetracycline",
        "1%",
        "Eye ointment",
        "tube",
        "Antibiotic (eye)",
        "eye ointment conjunctivitis red eye",
    ),
    (
        "CLOT1",
        "Clotrimazole cream",
        "Clotrimazole",
        "1%",
        "Cream",
        "tube",
        "Antifungal",
        "fungal skin cream ringworm itch",
    ),
    (
        "ADR1",
        "Adrenaline",
        "Epinephrine",
        "1mg/ml",
        "Injection",
        "ampoule",
        "Emergency",
        "epinephrine anaphylaxis emergency",
    ),
];

/// All draft common medicines (for tests / future full-list views).
pub fn common_medicines() -> impl Iterator<Item = CommonMedicine> {
    COMMON_MEDICINE_ROWS.iter().map(|r| CommonMedicine {
        code: r.0,
        name: r.1,
        generic_name: r.2,
        strength: r.3,
        dosage_form: r.4,
        unit: r.5,
        drug_class: r.6,
        keywords: r.7,
    })
}

/// Return up to 6 common-medicine suggestions matching code, name, generic,
/// strength/form, drug class, or everyday keyword.
pub fn search_common_medicines(query: &str) -> Vec<CommonMedicine> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    common_medicines()
        .filter(|m| {
            [
                m.code,
                m.name,
                m.generic_name,
                m.strength,
                m.dosage_form,
                m.drug_class,
                m.keywords,
            ]
            .iter()
            .any(|field| field.to_lowercase().contains(&q))
        })
        .take(6)
        .collect()
}

/// The draft common medicine corresponding to a stocked medicine, matched
/// by code, name, or generic name (case-insensitive).
pub fn common_for_medicine(
    name: &str,
    generic_name: Option<&str>,
    code: &str,
) -> Option<CommonMedicine> {
    let eq = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
    common_medicines().find(|m| {
        eq(m.code, code)
            || eq(m.name, name)
            || generic_name.is_some_and(|g| eq(m.generic_name, g) || eq(m.name, g))
    })
}

/// Whether a stocked medicine matches a prescription search query directly
/// or via its corresponding common medicine's keywords/class.
pub fn medicine_search_matches(
    name: &str,
    code: &str,
    generic_name: Option<&str>,
    query: &str,
) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    let direct = [name, code, generic_name.unwrap_or("")]
        .iter()
        .any(|f| f.to_lowercase().contains(&q));
    direct
        || common_for_medicine(name, generic_name, code).is_some_and(|m| {
            [m.name, m.generic_name, m.drug_class, m.keywords]
                .iter()
                .any(|f| f.to_lowercase().contains(&q))
        })
}

/// Dose prefill rule: use the medicine's strength only when the dose field
/// is still empty; never overwrite typed text.
pub fn dose_prefill(current: &str, strength: Option<&str>) -> String {
    if current.trim().is_empty() {
        if let Some(strength) = strength.map(str::trim).filter(|s| !s.is_empty()) {
            return strength.to_string();
        }
    }
    current.to_string()
}

/// Search the loaded diagnosis catalogue: up to 8 best matches for
/// the query (empty query = COMMON entries first), optionally
/// restricted to one category. Ranking is
/// `app_core::domain::diagnosis_catalog::search_score` — exact code
/// first, specific diagnoses before "unspecified" fallbacks.
pub fn search_diagnosis_entries(
    entries: &[app_core::domain::diagnosis_catalog::DiagnosisCatalogueEntry],
    query: &str,
    category: &str,
) -> Vec<app_core::domain::diagnosis_catalog::DiagnosisCatalogueEntry> {
    use app_core::domain::diagnosis_catalog::search_score;
    let mut scored: Vec<(
        i64,
        &app_core::domain::diagnosis_catalog::DiagnosisCatalogueEntry,
    )> = entries
        .iter()
        .filter(|e| category.is_empty() || e.category == category)
        .filter_map(|e| search_score(e, query).map(|s| (s, e)))
        .collect();
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.description.cmp(&b.1.description))
    });
    scored.into_iter().take(8).map(|(_, e)| e.clone()).collect()
}

/// One-line chip label for a catalogue entry.
pub fn diagnosis_label(
    entry: &app_core::domain::diagnosis_catalog::DiagnosisCatalogueEntry,
) -> String {
    match &entry.icd10_code {
        Some(code) => format!("{code} · {} ({})", entry.description, entry.category),
        None => format!("{} ({})", entry.description, entry.category),
    }
}

/// Append a phrase as its own line (assessment/lab-comment style):
/// no-op when empty or already present.
pub fn append_line(target: &mut String, text: &str) {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return;
    }
    if target.trim().is_empty() {
        *target = trimmed.to_string();
    } else if !target.contains(trimmed) {
        target.push('\n');
        target.push_str(trimmed);
    }
}

/// Append a phrase to a single-line field with a space separator
/// (TEXT result entry); no-op when already present.
pub fn append_phrase(target: &mut String, text: &str) {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return;
    }
    if target.trim().is_empty() {
        *target = trimmed.to_string();
    } else if !target.contains(trimmed) {
        target.push(' ');
        target.push_str(trimmed);
    }
}

/// Toggle a segment inside a `; `-separated one-line field
/// (lab order reasons): adds when absent, removes when present.
pub fn toggle_phrase(target: &mut String, phrase: &str) {
    let mut parts: Vec<String> = target
        .split(';')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if let Some(pos) = parts.iter().position(|p| p.eq_ignore_ascii_case(phrase)) {
        parts.remove(pos);
    } else {
        parts.push(phrase.to_string());
    }
    *target = parts.join("; ");
}

/// Whether a `; `-separated field contains `phrase`.
pub fn has_phrase(target: &str, phrase: &str) -> bool {
    target
        .split(';')
        .any(|s| s.trim().eq_ignore_ascii_case(phrase))
}

/// Toggle a chip term inside a comma-separated text field.
pub fn toggle_csv_term(target: &mut String, term: &str) {
    let mut parts: Vec<String> = target
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if let Some(pos) = parts.iter().position(|p| p.eq_ignore_ascii_case(term)) {
        parts.remove(pos);
    } else {
        parts.push(term.to_string());
    }
    *target = parts.join(", ");
}

/// Check if a CSV field currently contains `term` (case-insensitive).
pub fn has_csv_term(target: &str, term: &str) -> bool {
    target
        .split(',')
        .any(|s| s.trim().eq_ignore_ascii_case(term))
}

/// Informational allergy overlap nudge: checks whether any meaningful
/// token (len >= 4) in the patient's recorded allergies appears in the
/// medicine name or generic name.
pub fn allergy_overlap(
    allergies: Option<&str>,
    med_name: &str,
    generic: Option<&str>,
) -> Option<String> {
    let raw = allergies?.trim();
    if raw.is_empty() || raw.eq_ignore_ascii_case("none known") || raw.eq_ignore_ascii_case("nkda")
    {
        return None;
    }
    let hay = format!(
        "{} {}",
        med_name.to_lowercase(),
        generic.unwrap_or("").to_lowercase()
    );
    for token in raw.split([',', ';', '/', ' ']) {
        let t = token.trim().to_lowercase();
        if t.len() >= 4 && hay.contains(&t) {
            return Some(token.trim().to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_search_matches_everyday_terms() {
        use app_core::domain::diagnosis_catalog::DiagnosisCatalogueEntry;
        let entry = |code: &str, desc: &str, tier: &str, keys: &str| DiagnosisCatalogueEntry {
            id: uuid::Uuid::nil(),
            icd10_code: Some(code.into()),
            description: desc.into(),
            category: "Cardiovascular".into(),
            subcategory: None,
            keywords: keys.into(),
            tier: tier.into(),
            is_seeded: true,
            is_active: true,
            created_by: None,
            created_at: chrono::Utc::now(),
        };
        let entries = vec![
            entry(
                "I10",
                "Essential hypertension",
                "COMMON",
                "high bp blood pressure",
            ),
            entry("B50.9", "Falciparum malaria", "SPECIFIC", "malaria fever"),
        ];
        let hits = search_diagnosis_entries(&entries, "high bp", "");
        assert_eq!(
            hits.first().and_then(|h| h.icd10_code.as_deref()),
            Some("I10")
        );
        assert!(search_diagnosis_entries(&entries, "malaria", "")
            .iter()
            .any(|h| h.icd10_code.as_deref() == Some("B50.9")));
        assert!(search_diagnosis_entries(&entries, "", "Skin").is_empty());
        assert_eq!(
            diagnosis_label(&entries[0]),
            "I10 · Essential hypertension (Cardiovascular)"
        );
    }

    #[test]
    fn toggle_csv_adds_and_removes_terms() {
        let mut s = String::new();
        toggle_csv_term(&mut s, "Fever");
        assert!(has_csv_term(&s, "fever"));
        toggle_csv_term(&mut s, "Cough");
        assert_eq!(s, "Fever, Cough");
        toggle_csv_term(&mut s, "Fever");
        assert_eq!(s, "Cough");
    }

    #[test]
    fn allergy_overlap_catches_matching_token() {
        assert_eq!(
            allergy_overlap(Some("Penicillin"), "Amoxicillin", Some("Penicillin-class")),
            Some("Penicillin".to_string())
        );
        assert_eq!(
            allergy_overlap(Some("None known"), "Penicillin V", None),
            None
        );
        assert_eq!(allergy_overlap(Some("Peanuts"), "Paracetamol", None), None);
    }

    #[test]
    fn common_medicine_search_matches_everyday_terms() {
        assert!(search_common_medicines("").is_empty());
        assert!(search_common_medicines("panadol")
            .iter()
            .any(|m| m.code == "PCM500"));
        assert!(search_common_medicines("coartem")
            .iter()
            .any(|m| m.drug_class == "Antimalarial"));
        assert!(search_common_medicines("AMX500")
            .iter()
            .any(|m| m.name == "Amoxicillin"));
        assert!(search_common_medicines("penicillin")
            .iter()
            .any(|m| m.code == "AMX500"));
        assert!(search_common_medicines("a").len() <= 6);
    }

    #[test]
    fn stocked_medicine_matches_via_common_keywords() {
        assert!(medicine_search_matches(
            "Paracetamol",
            "PCM500",
            None,
            "panadol"
        ));
        assert!(medicine_search_matches(
            "Artemether-Lumefantrine",
            "X1",
            None,
            "coartem"
        ));
        assert!(!medicine_search_matches(
            "Paracetamol",
            "PCM500",
            None,
            "zzz"
        ));
        assert!(medicine_search_matches("Anything", "X", None, ""));
        assert_eq!(
            common_for_medicine("Amoxicillin 500mg", None, "amx500").map(|m| m.code),
            Some("AMX500")
        );
    }

    #[test]
    fn dose_prefill_only_fills_empty_dose() {
        assert_eq!(dose_prefill("", Some("500mg")), "500mg");
        assert_eq!(dose_prefill("  ", Some(" 250mg ")), "250mg");
        assert_eq!(dose_prefill("1g", Some("500mg")), "1g");
        assert_eq!(dose_prefill("", None), "");
        assert_eq!(dose_prefill("", Some(" ")), "");
    }

    #[test]
    fn allergy_overlap_catches_drug_class() {
        let amoxicillin = common_for_medicine("Amoxicillin", None, "AMX500").unwrap();
        assert_eq!(
            allergy_overlap(
                Some("Penicillin"),
                "Amoxicillin",
                Some(amoxicillin.drug_class)
            ),
            Some("Penicillin".to_string())
        );
    }
}
