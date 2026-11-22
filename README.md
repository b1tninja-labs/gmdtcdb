# gmdtcdb

The full GM Diagnostic Trouble Code database for the Chevrolet Volt, as a Rust crate with a query
interface. It is the DTC-database layer a live diagnostic tool consults.

It joins two sources at the DTC layer:

- the **841-code DTC-name table** shipped in the third-party **Voltage** app
  (`io.tripovan.voltage` v2.3.0), extracted from its `classes.dex` string pool
  (P 309, B 139, C 63, U 330), embedded as `data/dtc_names.json`, and
- GM's own **`17OBDG01 Hybrid Diagnostics`** monitor-certification fault-code set (OBD Group 1A,
  Chevrolet Volt), whose documented 1589 fault codes and 338-code overlap with the app table are
  recorded as sourced counts, with a spot-verified cross-reference for the representative codes.

The sibling `udsdiag` keeps only a small representative DTC subset; `gmdtcdb` is the complete
dataset and the join. It does not depend on `udsdiag` (it mirrors the DTC-format model
independently).

## Command line

```
gmdtcdb get P0A7F
gmdtcdb list --category network
gmdtcdb list --in-17obdg01
gmdtcdb counts
gmdtcdb encode P0A7F     # -> 0a7f   (SAE J2012 / ISO 15031-6, unverified)
gmdtcdb decode 0a7f      # -> P0A7F
```

`get` prints a code's app name, its category and whether GM's `17OBDG01` documents it (`in
17OBDG01` / `not in 17OBDG01`, known for every code). `counts` prints the dataset totals beside the
source aggregate counts.

## Library

```rust
use gmdtcdb::Database;

let db = Database::load();            // all 841 codes
let rec = db.get("P0A7F").unwrap();   // DtcRecord { code, name, category, in_17obdg01, gm_note }
let powertrain = db.by_category(gmdtcdb::Category::Powertrain);
let present = db.in_17obdg01();       // the documented-present subset
```

`in_17obdg01` is a `bool`, resolved for every code from the `data/obdg01_members.json` membership
list that `tools/extract_obdg01_membership.py` derives from GM `17OBDG01` itself — nothing is
guessed. `gm_note` carries a one-line GM monitor gist only for the spot-verified subset.

## Provenance and scope

The DTC-name table is extracted from the owner's own app build with `tools/extract_dtc_table.py`
(run in isolated mode, APK passed as an argument); the APK stays outside this repository. Only DTC
code/description strings are shipped — no VIN, order id, or other owner data. The cross-reference
and the aggregate counts come from `volt` `docs/GM-DTC-REFERENCE.md` (read-only). See
`docs/sources.md`.

The DTC services are ReadDTCInformation (`0x19`) and ClearDiagnosticInformation (`0x14`) of
ISO 14229-1:2013; the two-byte DTC packing follows SAE J2012 / ISO 15031-6, which is **not** in
`primarysource`, so `model::encode`/`decode` are marked unverified (`docs/iso-map.md`).

This crate is an offline reference. It opens no bus, sends no frame, and writes nothing to a
vehicle. Edition 2024, MSRV 1.85, `unsafe_code = "forbid"`. Apache-2.0.
