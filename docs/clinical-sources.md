# Clinical Catalog Sources & Usage

Authoritative, offline-first sources to expand `droryx`'s clinical catalogs without AI or runtime internet dependencies.

| Domain | Source(s) | Format / Notes | How `droryx` Uses It |
|---|---|---|---|
| **Diagnoses (ICD-10)** | **WHO ICD-10**, **CIEL** (Columbia International eHealth Lab / OpenMRS) | Free CSV/TSV; CIEL includes everyday synonyms | Everyday-term search (`"high bp"`, `"malaria"`, `"uti"`) auto-fills `code` + `description` so clinicians never memorize codes. |
| **Medicines & Dosing** | **Uganda Clinical Guidelines (UCG)**, **WHO Essential Medicines List (EML)**, **WHO Model Formulary** | Structured tables / national standard | Pre-seeded catalogue defaults (`generic_name`, `strength`, `dosage_form`, `unit`, typical adult `route` / `frequency` / `duration`). |
| **Allergies & Classes** | **OpenMRS / CIEL Allergen Lists**, **RxNorm** drug-class mappings | Free terminology tables | Upgrades token-overlap check into class-level allergy nudges (e.g. *Penicillin* flags *Amoxicillin*, *Ampicillin*, *Cloxacillin*). |
| **Vitals & Risk Score** | **NEWS2** (Royal College of Physicians), **WHO** adult/pediatric bands | Open clinical scoring spec | Optional combined early-warning risk badge (*Low / Medium / High*) + age-aware thresholds. |
| **Labs (future)** | **LOINC** | Free CSV (codes, names, units, specimen) | Standardized lab order names, reference ranges, and automatic out-of-range flagging. |

## Rollout Strategy
1. **Phase 1 (done):** Lightweight static slices in `crates/app-egui/src/screens/clinical_catalog.rs` with professional EHR SmartPhrase copy for Subjective (symptoms + onset), Objective (exam), Assessment (framing), Plan (supportive care + safety-netting), and quick Rx dosing chips.
2. **Phase 2 (next, when needed):** Curated `assets/catalog/*.csv` (top 150–300 primary-care ICD-10 + synonyms; top 100 UCG/EML medicines with drug-class tags), embedded via `include_str!` or loaded once into host SQLite (with FTS5 once lists exceed ~500 rows).
3. **Phase 3 (optional):** NEWS2 combined adult early-warning score and LOINC-backed lab orders following the same `search -> inline chip` pattern.

## Safety & Governance
- All flags, ranges, and allergy overlap checks are **informational visual nudges only** — never hard stops or autonomous clinical advice.
- Have a clinician review any curated ICD-10, UCG/EML, or NEWS2 table before production clinic use.
