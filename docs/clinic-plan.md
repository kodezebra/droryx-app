# DrOryx Clinic — Product Plan

DrOryx is a desktop-only hospital/clinic application (Rust + egui).
One host PC owns the only SQLite database; reception, consultation,
pharmacy, billing and administration are **workspaces in one app**,
not separate clients or databases. Physical PCs are clients that talk
to the host over HTTP/JSON (Axum). Only the host touches SQLite.

This plan supersedes earlier exploratory names (Flamingo HC, PulseHQ):
the product is **DrOryx**. Tablet/mobile are out of scope for now.

## Decisions (locked)

1. **No app login in MVP.** Authentication is the existing `lan-net`
   paired-device token. There is no `users` table yet; audit fields
   record the acting *device* (later: user). All workspaces are visible
   on all stations; the host still validates every input and status
   transition. Adding users later is one new migration.
2. **Patient extras are in scope:** `allergies`, `blood_group`,
   `chronic_conditions` — optional at registration, shown prominently
   in the patient header and consultation workspace.
3. **Roles per computer:** Standalone (single PC, no server) and
   Host/Client (one host + many stations) coexist. Exactly **one host
   per clinic database**; switching Standalone ↔ Host reuses the same
   database file, so no data moves. Clients show *Disconnected* (no
   offline write queue in v1) while the host is off.
4. **Printing is Phase 2.** MVP is on-screen records/receipts only.
5. **Money** is integer UGX (minor units are whole shillings);
   currency label lives in `app_settings`.
6. **Numbers are never reused.** Voided/cancelled documents keep
   their number with a void status.

## Human-readable numbering

Internal PKs are UUIDs. Business numbers are `UNIQUE`, generated on
the host inside the insert transaction from a `number_counters`
table (`key → value`, incremented atomically; rollback-safe so failed
inserts leave no gaps). Padding is a **minimum** width: numbers grow
past it instead of capping.

| Entity | Format | Reset | Example |
|---|---|---|---|
| Patient | `PT-{seq:06}-{check}` (Luhn over the sequence) | Never (lifetime MRN, WHO unit numbering) | `PT-000124-8` |
| Visit/encounter | `VS-{YYYYMMDD}-{seq:04}` | Daily | `VS-20261215-0007` |
| Invoice | `INV-{YYYY}-{seq:05}` | Yearly (fiscal audit) | `INV-2026-00128` |
| Receipt | `RCP-{YYYY}-{seq:05}` | Yearly | `RCP-2026-0107` |
| Prescription | `RX-{YYYYMMDD}-{seq:04}` | Daily | `RX-20261215-0005` |

Dates inside numbers follow ISO 8601: basic `YYYYMMDD` for daily
series, `YYYY` for yearly series. Stored timestamps are ISO 8601 UTC;
dates display as `YYYY-MM-DD` (local). The patient check digit is
computed from the right, so leading-zero padding never invalidates
it; patient search accepts the number with or without prefix/check
digit. Patient numbers are never reset or reissued (WHO Medical
Records Manual: one patient = one MRN for life).

## Schema (single SQLite DB, host only)

Migrations are versioned SQL files applied in order, all
`IF NOT EXISTS` so existing `droryx.db` files upgrade in place.
The starter's notes code/tables are removed (old databases keep their
unused `notes` table; it is no longer created or read).

| Migration | Contents |
|---|---|
| 0002 | `app_settings`, `number_counters`, `clinic_idempotency` |
| 0003 | `patients` (incl. allergies/blood group/chronic conditions) |
| 0004 | `appointments`, `queue_entries`, `encounters`, `vitals`, `clinical_notes`, `diagnoses` |
| 0005 | `medicines`, `stock_batches`, `stock_movements`, `prescriptions`, `prescription_items`, `dispensing_records`, `dispensing_items` |
| 0006 | `invoices`, `invoice_items`, `payments` |
| 0007 | `audit_logs` + indexes |
| 0014 | `diagnosis_catalogue` (seeded WHO ICD-10 ~727 rows + clinic-added, code optional); `diagnoses.catalogue_id` link column (uncoded diagnoses store `''` in the legacy code column, surfaced as `None`) |

Rules: foreign keys on; WAL + busy timeout (already set); dispensing
and receiving stock update batch quantities **and** write stock
movements in one transaction (FEFO allocation); invoice item
descriptions/prices are snapshots; balances are computed
(total − valid payments), never stored independently; signed clinical
notes are immutable (amendment is audited, added when needed);
payments are corrected by reversal, never deletion (reversal API in
Phase 2).

Statuses (validated on the host): queue
`WAITING/CALLED/IN_PROGRESS/COMPLETED/CANCELLED/NO_SHOW`;
encounter `IN_PROGRESS/CLOSED`; clinical note `DRAFT/SIGNED`;
prescription `PENDING/PARTIALLY_DISPENSED/DISPENSED`;
invoice `UNPAID/PARTIALLY_PAID/PAID`; appointment
`BOOKED/CHECKED_IN/CANCELLED/COMPLETED`.

## MVP workflow (the milestone that matters)

Reception finds/registers a patient → walk-in or appointment →
queue → nurse records vitals → doctor records SOAP note, ICD-10
diagnoses and prescription → pharmacy dispenses (FEFO stock
deduction + movement + invoice charge snapshot) → cashier's invoice
is generated from the encounter's actual services → payment
(cash/MTN MoMo/Airtel Money/bank/card, partial allowed, idempotent)
→ encounter closes, history preserved on the patient record.

Screens: Dashboard (exceptions only), Patients (+ profile),
Appointments & Queue, Consultation, Pharmacy, Billing, plus the
starter's Network and Settings.

## Phases

- **MVP (this branch):** the workflow above; audit logs; DB backup
  (existing `VACUUM INTO`); two-instance HTTP workflow test;
  two-computer LAN pilot by hand.
- **Phase 2:** laboratory workflow + result verification, printing
  (prescriptions/invoices/receipts), payment reversals, advanced
  stock (suppliers/purchasing), documents/attachments, clinical-note
  amendments, reports/exports.
- **Phase 3:** inpatient/wards, maternity, theatre, imaging,
  insurance, multi-facility, app login/roles.

Explicitly not building: separate databases per department, cloud
sync, microservices/brokers, AI features, mobile/tablet apps,
equipment integrations, a configurable permissions engine.

## Verification

`cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo fmt --check`, plus a host/client HTTP test of the full
workflow (pairing, denied unauthorized, numbering, dispense →
stock/balance effects, idempotent payment).
