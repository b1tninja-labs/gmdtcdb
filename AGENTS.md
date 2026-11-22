# Instructions for coding agents

`gmdtcdb` is the full GM Diagnostic Trouble Code database for the Chevrolet Volt: the 841-code
DTC-name table from the third-party Voltage app joined to GM's `17OBDG01 Hybrid Diagnostics`
fault-code set, with a query interface and the DTC display/on-wire format model. It is a Rust crate
(ported from an earlier Python slice). `PLAN.md` says what is in this slice, `ROADMAP.md` is the work
queue, and `docs/sources.md` records where the data came from. This file takes precedence over
`D:\code\AGENTS.md` for work in this project.

## Commands

Run from this directory, never from `D:\code`:

    cargo check --all-targets
    cargo clippy --all-targets -- -D warnings
    cargo fmt --check
    cargo test
    RUSTDOCFLAGS=-D warnings cargo doc --no-deps

`python -m projecthub shells verify --rust D:/code/gmdtcdb` runs them in one pass. CI also builds on
the MSRV (1.85). The `tools/` extractor is Python and is not part of the crate; it needs the owner's
APK and is run with `python -I tools/extract_dtc_table.py <base.apk> data/dtc_names.json`.

## Invariants

1. **The matrix and the code agree.** A `ROADMAP.md` row is `[ok]` only when it names a test that
   exists and would fail if the behaviour regressed. Rows are `Status | Obligation | Anchor | Test`.
2. **The dataset is extracted, not invented.** `data/dtc_names.json` is the app's own `classes.dex`
   string table, reproduced by `tools/extract_dtc_table.py`, and embedded with `include_str!`. Its
   row count and per-prefix counts are asserted against the documented 841 (`tests/counts.rs`). Do
   not hand-edit a code or a description into the data file; re-run the extractor. Likewise
   `data/obdg01_members.json` — the 338 app codes present in GM `17OBDG01` — is derived from the
   primary document by `tools/extract_obdg01_membership.py` (a code is a member when its DTC token
   appears in `17OBDG01`), its count asserted in `tests/counts.rs`; do not hand-add or remove a code
   to flip its `17OBDG01` membership, re-run the tool against the source. A code's membership is
   `true`/`false` from that derivation, never guessed. `data/obdg01_notes.json` (a one-line GM
   monitor gist per member) is a **vendored** extraction from 17OBDG01's table cells, taken once with
   a `pdfplumber` dev probe that is deliberately not committed (`docs/sources.md`); there is no
   committed regenerator and `pdfplumber` is not a dependency, so do not expect a tool to rebuild it,
   do not hand-write a monitor gist into it, and keep its keys a subset of the member list.
3. **No owner personal data.** DTC code/description strings only. No VIN, order id, phone, email or
   vehicle id enters this tree; a test enforces it. The APK stays outside the repository and is read
   in isolated mode (`python -I`) with the path passed as an argument.
4. **Protocol wording comes from `primarysource`, never memory.** The DTC services `0x19` / `0x14`
   are ISO 14229-1:2013 (§11.3 / §11.2); record citations in `docs/iso-map.md`. The two-byte DTC
   packing (SAE J2012 / ISO 15031-6) is not in `primarysource`, so `model::encode`/`decode` are
   marked unverified in the code and in `docs/iso-map.md`; do not present it as confirmed.
5. **No vehicle I/O; no dependency on `udsdiag`.** This crate opens no bus and writes nothing. It
   mirrors the DTC-format model independently rather than depending on the sibling. `unsafe_code =
   "forbid"`; the only runtime dependency is `serde_json`, to parse the embedded table. Edition 2024,
   MSRV 1.85.
