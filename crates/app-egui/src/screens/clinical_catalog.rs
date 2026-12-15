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

pub const PLAN_CHIPS: &[&str] = &[
    "Supportive care: adequate rest and oral hydration.",
    "Complete prescribed course; counselled on adherence and side effects.",
    "Review in 7 days (or sooner if symptoms persist).",
    "Safety-netting given: return urgently for fever, dyspnoea, chest pain, or worsening condition.",
    "Recheck BP and review outstanding results at next visit.",
    "Referral advised for specialist evaluation.",
];

/// `(code, title, everyday keywords)` for common primary-care diagnoses.
pub const COMMON_ICD10: &[(&str, &str, &str)] = &[
    (
        "B50.9",
        "Plasmodium falciparum malaria, unspecified",
        "malaria fever",
    ),
    ("B54", "Unspecified malaria", "malaria fever chills"),
    (
        "J06.9",
        "Acute upper respiratory infection",
        "uri cold flu cough sore throat",
    ),
    (
        "J03.9",
        "Acute tonsillitis, unspecified",
        "tonsils sore throat swallow",
    ),
    (
        "J18.9",
        "Pneumonia, unspecified",
        "chest infection cough fever",
    ),
    ("J45.9", "Asthma, unspecified", "wheeze shortness of breath"),
    (
        "I10",
        "Essential (primary) hypertension",
        "high bp blood pressure htn",
    ),
    (
        "E11.9",
        "Type 2 diabetes mellitus without complications",
        "diabetes sugar dm",
    ),
    (
        "N39.0",
        "Urinary tract infection, site not specified",
        "uti dysuria urine burning",
    ),
    (
        "K29.7",
        "Gastritis, unspecified",
        "stomach ulcer acid reflux epigastric",
    ),
    (
        "A09",
        "Infectious gastroenteritis and colitis",
        "diarrhoea diarrhea vomiting",
    ),
    ("A01.0", "Typhoid fever", "typhoid enteric fever"),
    (
        "D64.9",
        "Anaemia, unspecified",
        "anemia low hb pale fatigue",
    ),
    ("G43.9", "Migraine, unspecified", "headache migraine"),
    ("R51", "Headache", "headache pain head"),
    ("M54.5", "Low back pain", "backache lumbar pain"),
    ("H10.9", "Conjunctivitis, unspecified", "red eye pink eye"),
    (
        "L08.9",
        "Local infection of skin and subcutaneous tissue",
        "skin infection boil abscess",
    ),
    (
        "L20.9",
        "Atopic dermatitis, unspecified",
        "eczema rash itch",
    ),
    ("R50.9", "Fever, unspecified", "fever pyrexia"),
];

/// Return up to 6 ICD-10 matches matching code, title, or everyday keyword.
pub fn search_icd10(query: &str) -> Vec<(&'static str, &'static str)> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    COMMON_ICD10
        .iter()
        .filter(|(code, title, keywords)| {
            code.to_lowercase().contains(&q)
                || title.to_lowercase().contains(&q)
                || keywords.to_lowercase().contains(&q)
        })
        .take(6)
        .map(|(code, title, _)| (*code, *title))
        .collect()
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
    fn icd10_search_matches_everyday_terms() {
        let hits = search_icd10("high bp");
        assert!(hits.iter().any(|(code, _)| *code == "I10"));
        assert!(search_icd10("malaria")
            .iter()
            .any(|(code, _)| *code == "B50.9"));
        assert!(search_icd10("").is_empty());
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
}
