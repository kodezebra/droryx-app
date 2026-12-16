# DrOryx — Remaining Work (from docs/clinic-plan.md)

Checked items are done. Work top-to-bottom; merge each branch to
`main` only when verified and the owner says ready. No tag until the
pilot (step 3) passes.

## Now — review the UI redesign

- [ ] Owner visual pass: Billing (record-payment card), Consultation
      (storyboard column, stage chips, vitals grid), Patients/Queue/
      Pharmacy two-pane layouts — at 1366×768 and a wide window,
      zoom 80/100/125%. The agent could not drive clicks/resizes in
      its environment; wide paths are compile/logic-verified only.
- [ ] Fix anything found, on a fresh branch off `main`.

## Phase 4 gaps — safety (before new features)

- [x] Backup **restore** drill: swap `droryx.db` for a `VACUUM INTO`
      backup with the app closed; verify patients/encounters/audit
      intact. Document the procedure (Settings screen text).
      (`crates/app-core/tests/restore_backup.rs`; procedure in
      Settings → Your data.)
- [x] Concurrency race test: two HTTP clients dispensing the same
      prescription and paying the same invoice simultaneously —
      exactly one must win; stock/balance must stay consistent.
      (`crates/app-core/tests/concurrency_race.rs` — passes.)
- [ ] Two-instance manual run: `--serve-only` host in one data dir +
      second instance (`--mode client --data-dir ./client-data`),
      pair by hand, run the full workflow across both windows
      (discovery, pairing UX, reconnect after host restart).
      *Owner task (needs GUI clicks). Partially implies: serve-only
      host smoke verified 2026-12-15 (`/api/v1/health` 200 +
      identity, `/api/v1/patients` 401 unauthenticated, fresh DB in
      its own data dir). The full HTTP workflow incl. pairing is
      covered by `clinic_workflow.rs`.*
- [x] Screen-file sizes: `queue_screen.rs` / `patients_screen.rs`
      were ~319 lines (limit ~300) — split into
      `queue_context_screen.rs` / `patient_context_screen.rs`.

## Phase 5 — pilot (gate for first tag)

- [ ] Install on 2–3 clinic PCs (one host, rest clients); run real
      reception → queue → triage → consultation → pharmacy →
      cashier flow for a clinic day.
- [ ] Log every friction/bug found; fix by severity.
- [ ] Cut tested release: merge to `main` (`--no-ff`), tag `0.1.0`,
      push `main` + tag only (no branch upstreams).

## Phase 2 — next features (one branch each, in order)

- [ ] **Printing:** receipts, invoices, prescription labels.
      Decide tech first (egui-native print vs PDF crate) — spike,
      then implement cashier-first.
- [ ] **Simple payments:** flat discounts, due dates, company house
      accounts with FIFO lump sums (migration 0008; branch
      `feat/simple-payments`, verify then merge).
- [x] **Laboratory:** migration 0009 (0008 taken by simple payments;
      test catalogue seeded from the paper request form — sections,
      tube types (EDTA/plain/fluoride/citrate), panels incl. CBC,
      electrolytes, LFT, lipid profile and executive packages;
      local-first codes with LOINC optional, staff can create custom
      tests with their own values), orders from encounter or the Lab
      workspace, specimen accessioning (`SPC-` numbers), result
      entry by value type (number/choice/text) with snapshotted
      ranges/flags, verification (critical values require recording
      who was notified), amendments as new verified rows, results
      back into the patient record (flowsheet + trend, plain-words
      patient view), lab charges into billing (post-on-verify and
      invoice backfill), Laboratory workspace screen, dashboard
      pending-lab count. Remaining: printed lab reports/labels
      (with the general printing spike above).
- [ ] **Payment reversals:** reverse a payment as a new audited
      record (never delete); invoice status recomputes.
- [ ] **Clinical-note amendments:** audited correction flow for
      signed notes (new amendment note linked to original).
- [ ] **Pharmacy depth:** stock adjustments/returns with reasons,
      expiry write-offs, suppliers + purchasing orders.
- [ ] **Reports/exports:** daily visits, revenue by payment method,
      stock valuation, pending prescriptions/invoices — CSV/JSON.
- [ ] **Documents/attachments:** file metadata table + files in the
      data dir, shown on the patient profile. Only when needed.

## Phase 3 — later (do not start early)

- [ ] App login/users + roles (new migration; password hashing
      decision; audit actor becomes user, device stays transport auth).
- [ ] Inpatient wards/beds, maternity, theatre, imaging, insurance
      claims, multi-facility/sync, patient portal.

## Explicitly not building

Separate databases per department, cloud sync, microservices/brokers,
AI features, mobile/tablet apps, analyzer integrations, configurable
permissions engine. See `docs/clinic-plan.md` and
`docs/development-rules.md`.

## Standing verification gates (every branch)

- [ ] `cargo test --workspace`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo fmt --check`
- [ ] No `ScrollArea::horizontal`/`both` anywhere (grep).
- [ ] Visual check at 1366×768 before merging UI changes.
