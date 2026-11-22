# Sources

`gmdtcdb` is a dataset: the full GM DTC-name table joined to GM's `17OBDG01` fault-code set. Two
kinds of source feed it — the normative standards (read through `primarysource`, mapped in
[`iso-map.md`](iso-map.md)) and the material recovered in an authorized assessment of a GM vehicle
the owner holds. Nothing here came from a live vehicle; the crate opens no bus and writes nothing.

## The DTC-name table (841 codes)

- **`io.tripovan.voltage` v2.3.0 → `base.apk` → `classes.dex`.** The app ships its GM DTC-name table
  as a single newline-delimited string constant in the DEX string pool, each entry
  `CODE;DESCRIPTION`. `tools/extract_dtc_table.py` parses the string pool (string_ids →
  string_data_item: a ULEB128 length then NUL-terminated MUTF-8) and reads every `CODE;DESCRIPTION`
  entry. The run yields **841 codes (P 309, B 139, C 63, U 330)**, matching the counts documented in
  `volt` `docs/GM-DTC-REFERENCE.md`. The result is `data/dtc_names.json`, which the crate embeds with
  `include_str!` and parses with `serde_json` in `Database::load`.
- The APK is the owner's own app build under `D:\Research\voltage\` and is **not** committed. It is
  read in isolated mode (`python -I`, path passed as an argument). Only DTC code/description strings
  are emitted — no VIN, order id, or other owner data (`tests/counts.rs` enforces this).
- A few rows in the app are packed as a shared-description group, e.g.
  `C0010 C0019 C001C or C001D;Inlet Control/Outlet Control`. The extractor takes the
  semicolon-terminated code (`C001D`) as the named entry, which is what reproduces the documented 841.

## The cross-reference and the aggregate counts

- **`volt` `docs/GM-DTC-REFERENCE.md`** (branch `claude/obd-config-re-887200`, volt PR #2; read-only).
  The spot-verified ~46-row table of which app codes GM's `17OBDG01 Hybrid Diagnostics` carries, with
  a one-line monitor gist each, feeds `crossref::CROSSREF`. Its "Confidence and coverage" section is
  the authority for the aggregate counts in `crossref`:
  - app DTC-name table: **841** (P 309, B 139, C 63, U 330)
  - `17OBDG01` distinct fault codes: **1589** (P 1442, C 80, U 64, B 3)
  - codes present in **both**: **338** (P 269, U 49, C 20; B ≈ 0)
  Each count is asserted by `tests/counts.rs`, so the dataset cannot silently drift from the source.
- **GM `17OBDG01 Hybrid Diagnostics`** (2017, OBD Group 1A — Chevrolet Volt; sha256
  `06db764e…52604842`). GM's own monitor-strategy / malfunction-criteria reference, available through
  the `primarysource` `gm_*` tools. This is the authority for the **per-code membership join**, not
  just the aggregate counts: `tools/extract_obdg01_membership.py` reads the document's sha256-stamped
  extraction (`$PRIMARYSOURCE_HOME/gm/extracted/17OBDG01-hybrid.json`) and takes every app code whose
  DTC token (letter + four hex digits) appears in a section title or body. That yields the **1589**
  distinct 17OBDG01 tokens and the **338** shared with the app table — reproducing the `volt` counts
  above from the primary source — and writes the 338 shared codes to `data/obdg01_members.json`, which
  the crate embeds so `Database` resolves `in_17obdg01` (`true`/`false`) for every code. A code is a
  member when it is *documented in* 17OBDG01, even where it has no summary-table section of its own
  (e.g. `P0C04`, carried inside a neighbouring section).
- **GM monitor gist (`data/obdg01_notes.json`).** A one-line GM monitor description per member, taken
  from the `Monitor Strategy Description` column of 17OBDG01's fault tables (covers 281 of the 338
  members; the hand-verified `crossref::CROSSREF` gist is preferred where it exists). The column is a
  table cell, so it was read from the PDF's table geometry, not the flat `pdftotext` stream, which
  interleaves the columns and garbles the text. The extraction used a **one-time `pdfplumber` dev
  probe against the owner's local `17OBDG01 Hybrid Diagnostics.pdf` (sha256 `06db764e…`)**; per
  project policy `pdfplumber` is **not** carried as a dependency and the probe is not committed, so
  this file is a vendored artifact rather than one a committed tool regenerates. A `pdftotext`-only
  heuristic was evaluated and rejected: it reproduces the clean cells for only ~84% of rows and
  silently garbles the rest, which `tests/counts.rs` would not catch. Each gist is still a gist; the
  authoritative monitor text is the full 17OBDG01 section, reachable through `gm_*` (`gm_read`). GM's
  complete per-code monitor-criteria text remains out of scope (`ROADMAP.md`).

## Relationship to the siblings

- **`udsdiag`** (Rust) models the UDS/GMLAN services and carries a small representative DTC subset;
  `gmdtcdb` is the home of the full 841-row table. `gmdtcdb` does not depend on `udsdiag`; it mirrors
  the DTC-format model (`src/model.rs`) independently.
- **`volt` `docs/OBD-CONFIG.md`** records that the app reads and clears DTCs over UDS `0x19`
  ReadDTCInformation / `0x14` ClearDiagnosticInformation; those service ids are confirmed against
  ISO 14229-1:2013 (see [`iso-map.md`](iso-map.md)).

## Scope boundary

This crate holds the DTC dataset and the display/on-wire format model. It does **not** open a CAN
interface or any transport, derive or hold a key, or write to a vehicle. The two-byte DTC packing is
the conventional SAE J2012 / ISO 15031-6 format, marked unverified because neither document is in
`primarysource`.
