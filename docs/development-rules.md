# DrOryx — Development Rules

Working rules for implementing the clinic product. `AGENTS.md` at the
repo root remains authoritative for build commands, git workflow
(feature branch → `--no-ff` merge to `main`, no branch upstreams,
plain semver tags), and crate boundaries. These rules add the
product-specific discipline on top.

## Principles

- KISS. Simplest solution that works. No speculative features,
  settings, abstractions, or dependencies.
- Do exactly what the task asks. Note unrelated issues briefly;
  do not fix them inside an unrelated change.
- Never invent requirements, clinical rules, medicine/dosage detail,
  API behaviour, or library behaviour. Verify in the codebase first.
- Never claim a command, test, or build succeeded without seeing
  its output. Report failures honestly.
- Smallest correct change; reuse existing patterns (`lan-net`,
  `shared-ui`, notes-example shapes: domain → repo → service → api →
  screen). Do not rewrite working platform code.

## Architecture — do not deviate

- Rust + egui desktop app; Axum host; HTTP/JSON between stations.
- **One host, one SQLite database.** Only the host accesses SQLite;
  clients never open the database file and never sync/replicate it.
- Reception/consultation/pharmacy/billing/administration are
  workspaces within the one application sharing one encounter record.
  Physical PCs are clients. No per-department databases or servers.
- Business rules live in `app-core` services, validated on the host —
  never scattered across egui screens or trusted from clients.
- Screens = `crates/app-egui/src/screens/`; product config (app id,
  service name, port, db name) only in `crates/app-core/src/config.rs`.
  Files stay one responsibility each; aim ≤ ~300 lines (up to ~500
  when cohesive) — split by responsibility, not by count alone.

## Data and clinical safety

- Preserve data. Never silently delete clinical/financial records;
  correct mistakes with audited amendments/reversals.
- Use transactions for operations that must succeed/fail together
  (dispensing + stock movement + charges; payment + invoice status).
- Migrations explicit, versioned, `IF NOT EXISTS`; no schema change
  without a task-related reason. Numbers (patient/visit/invoice/
  receipt) are never reused.
- Signed clinical notes do not silently change. Record an audit log
  entry for patient edits, signing, dispensing, stock adjustments,
  payments, and reversals.
- Payments/dispensing must be idempotent (retry of the same request
  must not double-charge or double-dispense).
- Never log tokens, pairing codes, or Authorization headers.
  Discovery is not authorization — pairing is required.

## Rust standards

- Idiomatic, readable Rust; small focused functions; clear names.
- Avoid `.unwrap()`/`.expect()` in production paths (tests and the
  existing proven spots excepted); handle and propagate errors.
- Avoid unnecessary cloning/allocations, generics, traits, macros.
- Minimal dependencies; prefer proven crates already in the workspace.

## UI/UX

- Calm, clear, practical: warm neutrals, one orange accent, Inter,
  Lucide icons with labels, tables for tabular data, whitespace over
  card-in-card. Design for 1366×768 clinic PCs, mouse + keyboard.
- No control without working functionality. No gradients/animation
  for decoration. Use the existing `theme.rs` palettes (the deepened
  accent exists because the raw orange fails AA for text).
- Allergies/abnormal values are shown contextually where the action
  happens (consultation Storyboard card with `danger` border tint,
  inline `⚠` marker in Patients list).
- **Cards**: Always use `components::section_card` (never raw
  `shared_ui::components::card` directly) so every card in a stack
  fills its container width uniformly.
- **Tables**: Uniform single-line `44px` rows (`ROW_HEIGHT`), wrapped
  inside `section_card` with `table_toolbar`. Truncate all text cells
  via `text_cell` / `link_cell` with full values (including secondary
  IDs, units, generics) in hover tooltips and detail panes. Right-align
  numeric headers (`header_label_right`) and values (`number_cell`;
  `warning` tint for low stock `<= 5`). Show `table_empty` when a
  filter matches no rows.
- **Hybrid row selection**: Make the primary identifier cell clickable
  (`link_cell`) to select context, and keep explicit right-aligned
  action buttons (`Details` / `Start` / `Open`) for primary actions.
- **Workspace chrome**: Topbar owns the screen title (do not duplicate
  `ui.heading` underneath). Side-by-side table panes use
  `PANE_BREAKPOINT` (`1040.0`). Use focused tabs when a pane has
  distinct tasks (e.g. Pharmacy `Stock` | `Add medicine` | `Receive
  stock`). Pin the global primary action (`+ New Patient`) at the
  bottom of the sidebar.
- **Dashboard bento**: Asymmetric flow card + `2×2` KPI grid (soft
  `accent_soft` peach wash on the `Alerts` card when non-zero) above
  `Up next` and `Needs attention` semantic-dot feeds.

## Workflow

1. Understand the request; inspect the relevant files.
2. State the intended change briefly.
3. Smallest correct implementation.
4. Run the relevant checks (`cargo test`, clippy, fmt for touched
   crates; full workspace before merge).
5. Summarize exactly what changed and what was tested.

When in doubt, preserve the existing system and ask before making
a significant change. Do not be clever; do not expand the task.
