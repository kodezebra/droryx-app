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
2. **Phase 2 (done):** Diagnosis catalogue shipped DB-backed instead of CSV: ~727 curated WHO ICD-10 rows in `app-core/src/domain/diagnosis_catalog/` (18 categories incl. subcategories + everyday keywords + COMMON/SPECIFIC/RARE/FALLBACK ranking tiers), seeded into host SQLite by migration 0014 with stable code-derived IDs. Clinicians can save code-less diagnoses on a visit and optionally into the catalogue; frequent uncoded entries are candidates for promotion into the seed. Top ~100 UCG/EML medicines remain the static draft list in `clinical_catalog.rs`. FTS5 is unnecessary at this size (scored in-memory search over the loaded catalogue).
3. **Phase 3 (optional):** NEWS2 combined adult early-warning score and LOINC-backed lab orders following the same `search -> inline chip` pattern.

## Safety & Governance
- All flags, ranges, and allergy overlap checks are **informational visual nudges only** — never hard stops or autonomous clinical advice.
- Have a clinician review any curated ICD-10, UCG/EML, or NEWS2 table before production clinic use.
