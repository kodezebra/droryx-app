# Changelog

All notable changes to this starter are documented here. Versions are plain
semver tags on `main` (`AGENTS.md`); in `0.x`, patch = fixes, minor = features.

## Unreleased

### Added — diagnosis catalogue (branch `feat/diagnosis-catalogue`)

- Seeded diagnosis catalogue (~727 WHO ICD-10 entries, 18 categories
  with subcategories and everyday keywords, tiered search ranking so
  specific diagnoses beat "unspecified" fallbacks) stored in the host
  SQLite DB (migration 0014) instead of a hard-coded UI list of 20.
- Code-optional diagnoses: a clinician can save a diagnosis by
  description alone (no ICD-10 code known), pick a catalogue entry,
  or type a code not in the catalogue. Tick "Save to diagnosis
  catalogue" to also add the entry for future searches (Clinician/
  Admin only, deduped, audit-logged).

## 0.1.0 — 2026-12-16

### Changed — host/UI split (branch `refactor/host-ui-split`)

- The embedded server moved out of the window into a background
  binary, `droryx-host` (new crate `app-host`): it owns the
  database, the Axum API, mDNS advertising, and a loopback web
  console at `/ui` (status, pairing code, backup, shutdown).
  Closing the app window no longer stops sharing; the picker
  spawns the host detached and the window talks to it over HTTP
  (loopback for Host/Standalone, LAN client flow unchanged).
- Standalone now also runs the host process, bound to loopback
  only (`--loopback-only`: no LAN listener, no mDNS, no firewall
  prompt). Role switches shut the old mode down and respawn.
- Additive API: `GET /status` + `/api/v1/status`, loopback-gated
  `POST /api/v1/admin/backup|shutdown`, and
  `POST /api/v1/pair/start` (host-local device only — a paired
  remote device cannot mint pairing codes).
- Removed: `--serve-only` on the window binary (superseded by
  `droryx-host`); in-process SQLite access from the UI
  (pairing/devices/backup are HTTP now). Wire protocol stays
  `/api/v1`; existing clients are unaffected.
- Deferred (later branches): async UI job dispatcher (no UI
  blocking I/O), tray/autostart, browser `/m/*` pages, crate
  rename `app-egui` → `app-ui`.

## 0.0.1 — 2026-12-16

Imported from the Rust Desktop Starter as a clean history at version `0.0.0`.

### Added — staff, payroll, users (branch `feat/app-users`)

- Staff directory (simple HR): free-text job titles, departments
  replaced by titles (cook, driver, surgeon…), active/on-leave/inactive
  lifecycle — records are deactivated, never deleted.
- Monthly payroll: PAYE (URA bands, charged after employee NSSF) and
  NSSF 5% employee / 10% employer, one locked run per month with
  frozen per-person snapshots.
- App users and roles: staff-linked logins (password for Admin/Billing,
  PIN for others, argon2-hashed), sessions, manual lock/logout from
  the header avatar menu, admin credential resets with forced change,
  server-side role gates per workspace, audit actor = signed-in user.
  Sign-in uses the Stride lock-screen stage (person picker, PIN pad)
  and Plus Jakarta Sans as the product typeface.

### Added — clinic MVP (branch `feat/droryx-clinic-mvp`)

- Clinic domain replacing the starter `notes` example: patients (lifetime
  `PT-######-C` numbers with Luhn check digit, allergies/blood group/chronic
  conditions), appointments & queue, encounters with vitals, SOAP notes
  (draft/signed) and ICD-10 diagnoses.
- Pharmacy: medicine catalogue, FEFO stock batches + movement ledger,
  prescriptions from consultations, dispensing transaction (stock +
  movements + invoice charge, idempotent).
- Billing: invoices generated from actual encounter services (price
  snapshots), partial payments (cash/MTN MoMo/Airtel Money/bank/card)
  with yearly receipt numbers, computed balances.
- Human-readable numbering via host counters (`PT-`, `VS-YYYYMMDD-`,
  `INV-YYYY-`, `RCP-YYYY-`, `RX-YYYYMMDD-`); numbers never reused.
- Audit log for patient, clinical, stock, dispensing and payment actions
  (actor = paired device; app login deferred).
- Screens: Overview, Patients, Appointments & Queue, Consultation,
  Pharmacy, Billing & Finance — on the existing host/client/standalone
  shell. Product plan and rules: `docs/clinic-plan.md`,
  `docs/development-rules.md`.
- End-to-end HTTP workflow test (`clinic_workflow.rs`) covering pairing,
  numbering, dispense→stock/balance effects, and idempotent payments.

### Added — laboratory (branch `feat/laboratory`)

- Test catalogue (migration 0009) seeded from the clinic's paper request
  form: Hematology, Serology & Immunology, Clinical Chemistry, Renal/
  Liver/Pancreatic function, cardiac markers, lipid profile, executive
  packages, Microbiology/Mycology/Cytology/Histology and write-ins, with
  specimen + tube defaults (EDTA purple, plain red, fluoride gray,
  citrate blue). Local-first test identity — LOINC is optional and
  prefilled only where known; staff can create custom tests/panels with
  their own number/choice/text values, ranges, synonyms and prices.
- Workflow: order (`LAB-YYYYMMDD-####`) from a consultation or the Lab
  workspace → specimen accession (`SPC-…`) → result entry with
  catalogue-locked units and snapshotted reference ranges/flags
  (plain-words labels) → verification (critical `HH/LL` requires
  recording who was notified) → patient flowsheet/trend views and
  invoice charges (`LABORATORY` lines, price snapshots, both
  post-on-verify and invoice-backfill paths). Verified results are
  amended as new rows; originals are superseded, never edited.
- Screens: Laboratory workspace (worklist, new order, catalogue,
  patient results), a Laboratory section in Consultation, and a
  pending-lab count on the dashboard. HTTP workflow test in
  `lab_workflow.rs`. Printed lab reports/labels remain with the
  general printing spike.
- Catalogue tab is side-by-side (list left, create/edit form right on
  wide windows): clicking any test — including seeded ones such as
  GTT — loads it into the form to edit price/ranges/values via
  `PUT /lab-tests/{id}`; local codes and order snapshots are preserved.
- Quick-comment pills, smart per test: each test can carry its own
  phrases (seeded for malaria/CBC/urinalysis/cultures/HIV etc., editable
  in the catalogue form, migration 0010). TEXT result rows offer that
  test's pills; the verify report comment offers generic phrases plus
  flagged tests' pills and context suggestions (critical phoned/read
  back, rejected sample) — insertions only on click, never automatic.
  Order-reason and amendment-reason pills mirror the assessment form.

### Notes

- Printing, payment reversals, and app login/roles are
  Phase 2+ (see `docs/clinic-plan.md`). No tag cut yet; two-computer LAN
  pilot still pending before `0.1.0`.

## 0.4.0 (starter)

### Added

- `crates/shared-ui`: reusable visual system (tokens, AA-checked palettes,
  Inter/JetBrains fonts, Lucide icons, widget primitives, shell regions) and
  a live showcase (`cargo run -- --showcase`).
- POS/Clinic button tiers and inputs: primary/secondary/quiet/danger/
  destructive + compact heights, measured widths, scoped focus rings, footer
  helper; text/secret/multiline/unit/prefixed fields and inline errors.
- Settings screen: Light/Dark/Contrast palettes and display zoom ladder,
  persisted between launches.
- Data safety: notes JSON export/import and a consistent SQLite backup
  (`VACUUM INTO`) on the host/standalone computer.
- Windows installer (Inno Setup 6): per-user install without admin rights,
  Start menu + optional desktop shortcut (checked), branded uninstaller,
  branded EXE/shortcut icon. Portable ZIP remains as a fallback.
- Generated app icon (PNG/ICO), embedded in the EXE as a Windows resource and
  used as the runtime window icon; Linux hicolor icons for the `.desktop` file.
- CI validates the Inno Setup script on every Windows PR; release builds
  attach the installer, both archives, and checksums.

### Changed

- Real screens now use the shared shell/components instead of bare egui
  widgets; the design-token guard covers all screens.
- Product identity/version text updated throughout.

### Notes

- Still a starter: no offline write queue, TLS, accounts/RBAC, printing, or
  code signing. Unsigned installer shows SmartScreen on first run.
