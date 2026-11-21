# Sources

`gmdtcdb` is a dataset: the full GM DTC-name table joined to GM's `17OBDG01` fault-code set. Two
kinds of source feed it — the normative standards (read through `primarysource`, mapped in
[`iso-map.md`](iso-map.md)) and the material recovered in an authorized assessment of a GM vehicle
the owner holds. Nothing here came from a live vehicle; the package opens no bus and writes nothing.

## The DTC-name table (841 codes)

- **`io.tripovan.voltage` v2.3.0 → `base.apk` → `classes.dex`.** The app ships its GM DTC-name table
  as a single newline-delimited string constant in the DEX string pool, each entry
  `CODE;DESCRIPTION`. `tools/extract_dtc_table.py` parses the string pool (string_ids →
  string_data_item: a ULEB128 length then NUL-terminated MUTF-8) and reads every `CODE;DESCRIPTION`
  entry. The run yields **841 codes (P 309, B 139, C 63, U 330)**, matching the counts documented in
  `volt` `docs/GM-DTC-REFERENCE.md`. The result is `gmdtcdb/data/dtc_names.json`.
- The APK is the owner's own app build under `D:\Research\voltage\` and is **not** committed. It is
  read in isolated mode (`python -I`, path passed as an argument). Only DTC code/description strings
  are emitted — no VIN, order id, or other owner data (`tests/test_counts.py` enforces this).
- A few rows in the app are packed as a shared-description group, e.g.
  `C0010 C0019 C001C or C001D;Inlet Control/Outlet Control`. The extractor takes the
  semicolon-terminated code (`C001D`) as the named entry, which is what reproduces the documented 841.

## The cross-reference and the aggregate counts

- **`volt` `docs/GM-DTC-REFERENCE.md`** (branch `claude/obd-config-re-887200`, volt PR #2; read-only).
  The spot-verified ~46-row table of which app codes GM's `17OBDG01 Hybrid Diagnostics` carries, with
  a one-line monitor gist each, feeds `crossref.CROSSREF`. Its "Confidence and coverage" section is
  the authority for the aggregate counts in `crossref`:
  - app DTC-name table: **841** (P 309, B 139, C 63, U 330)
  - `17OBDG01` distinct fault codes: **1589** (P 1442, C 80, U 64, B 3)
  - codes present in **both**: **338** (P 269, U 49, C 20; B ≈ 0)
  Each count is asserted by `tests/test_counts.py`, so the dataset cannot silently drift from the
  source.
- **GM `17OBDG01 Hybrid Diagnostics`** (2017, OBD Group 1A — Chevrolet Volt). GM's own
  monitor-strategy / malfunction-criteria reference, available through the `primarysource` `gm_*`
  tools. Only a one-line gist per documented code is carried here; the per-code monitor text and the
  full 338-code membership join are deferred (`ROADMAP.md` §2).

## Relationship to the siblings

- **`udsdiag`** models the UDS/GMLAN services and carries a ~30-entry representative DTC subset in its
  `dtc.py`; its `docs/sources.md` names `gmdtcdb` as the home of the full 841-row table.
  `gmdtcdb` does not import `udsdiag`; it mirrors the DTC-format model independently.
- **`volt` `docs/OBD-CONFIG.md`** records that the app reads and clears DTCs over UDS `0x19`
  ReadDTCInformation / `0x14` ClearDiagnosticInformation; those service ids are confirmed against
  ISO 14229-1:2013 (see [`iso-map.md`](iso-map.md)).

## Scope boundary

This package holds the DTC dataset and the display/on-wire format model. It does **not** open a CAN
interface or any transport, derive or hold a key, or write to a vehicle. The two-byte DTC packing is
the conventional SAE J2012 / ISO 15031-6 format, marked unverified because neither document is in
`primarysource`.
