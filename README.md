# DrOryx

DrOryx is built on the Rust Desktop Starter platform: one host PC owns the
database, other PCs are thin clients over HTTP. Networking is solved once in
a shared crate; the product is mostly business logic, database, and screens.

Version `0.0.0` ships the **clinic MVP** end-to-end: register a patient →
queue → vitals → consultation (SOAP note, ICD-10 diagnoses, prescription) →
pharmacy dispensing (FEFO stock) → invoice from actual services → payment →
visit closed — all stations sharing the one host database. Product plan,
schema, numbering rules, and locked decisions live in
[`docs/clinic-plan.md`](docs/clinic-plan.md); working rules in
[`docs/development-rules.md`](docs/development-rules.md).

## Use (no flags, no terminal)

Double-click the app. On first launch a picker asks how this computer will
be used — the answer is remembered, and every later launch opens straight
into the app:

- **Host computer** — keeps the data, shares it with other computers.
  Pair others from **Network → Allow a new computer** (6-digit code,
  valid 2 minutes). Clients reconnect automatically after pairing once.
- **Just me (standalone)** — everything stays on this computer: no server,
  no discovery, no firewall prompt.
- **Connect to a host** — find the host on the LAN (or type its address),
  enter the code shown on the host once, done.

Roles can be changed later in **Network** (“Share with other computers”,
“Disconnect”, “Choose a different setup…”). Discovery is mDNS with a
manual-IP fallback; discovery is not authorization — pairing is required.
The host stores only token hashes and can revoke a device instantly.
Token storage: OS keyring when available, restricted file fallback otherwise.

- **User guide:** [`docs/user-guide.md`](docs/user-guide.md) — plain-language
  training guide for clinic staff: concepts and terms, the daily patient
  workflow, a chapter per login role (including Administrator user
  management), practice exercises, and gotchas/troubleshooting.
  Printable version: [`docs/user-guide.pdf`](docs/user-guide.pdf)
  (regenerate with `python3 scripts/build-user-guide-pdf.py`).

- **Settings** (sidebar): appearance (Light/Dark/Contrast) and display zoom,
  remembered between launches. **Your data** exports all patients to a JSON file,
  imports patients from `exports/patients-import.json` in the data folder
  (imported patients are created fresh with new patient numbers), and — on the
  host computer — writes a consistent snapshot of the database to `backups/`
  in the data folder.

- **Host/client, no sync engine (v1).** The host's SQLite database
  (WAL + busy timeout) is the single source of truth. Clients send
  requests; if the host is unreachable the app shows *Disconnected*
  instead of queueing writes. Never open the host DB over a file share.
  The host window warns before leaving Host role while sharing
  (closing the window is always safe — the host process keeps
  serving), and shows a persistent “Sharing at \<LAN-IP\>:8899” banner.
  Discovery is continuous (hosts appear/leave live, keyed by host
  identity — a changed IP is picked up automatically), notes refresh
  in the background with backoff, and a saved client reconnects by
  itself when its host comes back. Since 0.1.0 the server is a
  separate `droryx-host` process: closing the window keeps sharing
  (check `http://<host>:8899/ui` from this computer).
- Plain HTTP on a **private** LAN is the v1 trade-off; TLS is a later step.

## Architecture

```
Host PC                              Client PCs
┌─────────────────────────┐          ┌─────────────────────────┐
│ droryx-host (background)│          │ app-egui (client role)  │
│  ├─ Axum API (app-core) │  HTTP    │  ├─ same screens        │
│  ├─ SQLite (authoritative)◄───────►│  └─ lan-net client      │
│  ├─ lan-net server + mDNS advertise└─────────────────────────┘
│  └─ /ui server page (loopback)     ▲ loopback HTTP
└─────────────────────────┘          │
┌─────────────────────────┐          │
│ app-egui (host/standalone window)─┘  (window only; spawns/attaches host)
└─────────────────────────┘
Standalone role: window + loopback-only droryx-host (no LAN, no mDNS).
```

- **Stack:** Rust, `tokio` + `axum` + `reqwest` (rustls), `rusqlite`
  (bundled SQLite), `serde`, `uuid`, `tracing`, and `egui`/`eframe`
  for the window on Windows/Linux; the server runs as the sibling
  `droryx-host` background binary. No broker, no custom
  TCP protocol. On Windows the UI renders with **wgpu (D3D12)** — Windows
  ships a WARP software adapter, so it opens even with no vendor graphics
  driver (where Glow fails: Microsoft's basic driver is OpenGL 1.1 only).
  Linux renders with Glow (Mesa llvmpipe covers VMs). This matches the
  proven stride product configuration. The exe is a GUI-subsystem
  binary — no cmd window on double-click; launched from a terminal it
  re-attaches to that console so diagnostics still print.
- **Windows builds statically link the MSVC CRT** (`.cargo/config.toml`), so
  the exe needs no Visual C++ Redistributable — CI audits this with `dumpbin`.
- **Windows startup failures** go to `%LOCALAPPDATA%\droryx\app.log`
  (plus `panic.log`) and a native error dialog — never a silent
  flash-and-close. `droryx --check` runs support diagnostics
  (data-dir writable, host port bind, saved-host reachability).
- **Firewall:** if Windows asks to allow the app, choose **Private**
  networks only. On Windows, the picker and Network screens include a
  “Windows network” check: it detects a Public-classified network
  and/or missing firewall rules and offers a one-click fix (one UAC
  prompt; falls back to showing the exact `netsh` commands). Linux
  gets the same treatment in the picker/Network screens: a plain-
  language firewall check with a one-click fix via the system
  password prompt (`pkexec` + `firewall-cmd`/`ufw`, scoped to this
  app's ports only) and copyable commands if the prompt is declined.
  Apart from that, check both PCs are on the same LAN; the host's
  Network screen shows this computer's `IP:8899` address for manual
  pairing.

## Crates

| Crate | Role |
|---|---|
| `crates/lan-net` | Shared and reusable: discovery, server/client bootstrap, pairing, device tokens, connection state. No product code. Optional egui widgets behind the `egui-ui` feature. |
| `crates/app-core` | This product (clinic): `domain/` (patients, encounters/clinical, pharmacy, billing, numbering), `db/` (versioned migrations + repositories), `services/` (host-side business rules), `api/` (HTTP routes). |
| `crates/app-egui` | Desktop binary `droryx`: picker + screens (HTTP client only since 0.1.0). Screens under `src/screens/`; settings/startup/logging in `src/settings.rs`, `src/startup.rs`, `src/logging.rs`. |
| `crates/app-host` | Background binary `droryx-host`: Axum API + SQLite + mDNS + `/ui` server page, `--loopback-only` for standalone. Spawned detached by the window; survives window close. |
| `crates/shared-ui` | Shared visual system, presentation only: design tokens (`Rgb`/`Palette`, WCAG-derived accent ink), theme + Inter/JetBrains fonts, widget primitives, Lucide icon vocabulary, and shell regions (rail/sidebar/status/workspace), behind the `widgets`/`icons`/`shell` cargo features. No entry-point ownership — the app keeps window/renderer/startup. Product palette values live in `app-egui/src/theme.rs`. Run the showcase with `cargo run -- --showcase`. |

Product identity (app id, mDNS service name, port, db filename) lives in one
place: `crates/app-core/src/config.rs`. The picker, pairing, discovery,
logging, and Windows behaviour come free in every clone — your work is the
marked example modules only.

## Run (developers)

```sh
cargo run            # plain: first-run picker, or the saved role after that
cargo run -- --check # support diagnostics, no window needed
```

Developer overrides (never needed by end users): `--mode host|client|standalone`,
`--data-dir PATH`, `--port N`, `--name LABEL`, `--host URL`,
the `droryx-host` binary (host server without a window, for terminal
debugging/CI; the window spawns it automatically),
and `--renderer glow|wgpu` (Windows support override). To test
host + client on one machine:

```sh
cargo run                                  # terminal 1: pick Host, note the code
cargo run -- --mode client --data-dir ./client-data   # terminal 2: pair with the code
```

Data (database, settings, tokens, logs) lives in the platform data dir
(`droryx`) unless `--data-dir` is given. Windows packaging note:
the app must be allowed through Windows Firewall on a *Private* network;
a proper installer that adds the rule is planned after the portable
release (below). Unsigned builds may trigger SmartScreen
(“More info” → “Run anyway”).

## Distribution

Pushing a semver tag (`0.2.0`, `0.3.0`, …) on `main` runs
`.github/workflows/release.yml`: it builds Linux (ubuntu-22.04) and
Windows (MSVC) release binaries, audits Windows DLL dependencies, and
attaches archives **and a Windows installer** (plus `SHA256SUMS.txt`) to
a GitHub Release.

- **Windows (recommended):** `droryx-<version>-windows-setup.exe`
  (Inno Setup 6). Per-user install — no admin rights — with Start menu
  shortcuts, an optional desktop shortcut (checked by default), a branded
  uninstaller, and a branded EXE/shortcut icon. Build it locally with
  `pwsh scripts/build-windows-installer.ps1 -Version 0.0.0` (needs
  `choco install innosetup -y`). The plain `.zip` remains as a portable
  fallback. Unsigned builds still show SmartScreen on first run.
- **Linux:** `.tar.gz` with the binary, a `.desktop` file that uses the
  bundled `droryx` icon, and hicolor PNGs for 48px/256px.

CI (`ci.yml`) runs fmt/clippy/tests on Linux + Windows for every push/PR,
including a Windows launch-and-health smoke test.

## Verify

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
cargo test -p lan-net --test discovery -- --ignored --nocapture   # live mDNS check
```

`crates/lan-net/tests/echo_route.rs` is the reuse proof: a new "product" is
a state type plus one protected route. `crates/app-core/tests/clinic_workflow.rs`
exercises pairing, patient numbering, queue → vitals → prescription →
dispensing → invoice → payment over real HTTP between two clients.

## Clinic product

The clinic workflow runs on the starter platform unchanged: `lan-net`
(discovery, pairing, tokens) and the picker/settings/logging shell are
untouched; the product is `app-core` domain/db/services/api plus egui
screens, following the same shapes per entity:
`domain/<thing>.rs` → `db/<thing>_repo.rs` + migration →
`services/<thing>_service.rs` → `api/<thing>.rs` → `screens/<thing>_screen.rs`,
wired in `app-core/src/api/mod.rs` and `app-egui/src/adapter.rs`.

Key rules (full plan in [`docs/clinic-plan.md`](docs/clinic-plan.md)):
one host + one SQLite database for all workspaces; no app login in MVP
(paired-device identity + audit trail); human-readable numbers that
never reset for patients (`PT-000124-8`, Luhn-checked) and reset daily/
yearly for visits/invoices/receipts; exactly one host per clinic —
Standalone, Host, and Client are per-computer roles over the same
database file.

Laboratory (Phase 2): a local-first test catalogue seeded from the
paper request form (custom tests/panels can be created with their own
values; LOINC is optional), orders from the consultation, specimen
accessioning, result entry with snapshotted ranges/flags, verification
(critical values require recording who was notified), amendments as new
rows, patient flowsheet/trend views, and laboratory charges on the
encounter invoice — in the Laboratory workspace and a consultation
section. Printed lab reports are still to come with general printing.

## Workflow

See `AGENTS.md`: feature branches merge into `main`, plain semver tags
(`0.1.0`, `0.2.0`, …) only on tested release merges, only `main` is pushed.
