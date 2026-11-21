# gmdtcdb

The full GM Diagnostic Trouble Code database for the Chevrolet Volt, with a query interface.

It joins two sources at the DTC layer:

- the **841-code DTC-name table** shipped in the third-party **Voltage** app
  (`io.tripovan.voltage` v2.3.0), extracted from its `classes.dex` string pool
  (P 309, B 139, C 63, U 330), and
- GM's own **`17OBDG01 Hybrid Diagnostics`** monitor-certification fault-code set (OBD Group 1A,
  Chevrolet Volt), whose documented 1589 fault codes and 338-code overlap with the app table are
  recorded as sourced counts, with a spot-verified cross-reference for the representative codes.

The sibling `udsdiag` carries only a ~30-entry representative DTC subset in its `dtc.py`; `gmdtcdb`
is the complete dataset and the join. It does not depend on `udsdiag` (it mirrors the DTC-format
model independently).

```
python -m gmdtcdb get P0A7F
python -m gmdtcdb list --category network
python -m gmdtcdb list --in-17obdg01
python -m gmdtcdb counts
python -m gmdtcdb encode P0A7F     # -> 0a7f   (SAE J2012 / ISO 15031-6, unverified)
python -m gmdtcdb decode 0a7f      # -> P0A7F
```

`get` prints a code's app name, its category and whether GM's `17OBDG01` documents it (`in 17OBDG01`
/ `not in 17OBDG01` / `membership not documented` for codes outside the spot-verified subset — no
guesses). `counts` prints the dataset totals beside the source aggregate counts.

## Programmatic use

```python
from gmdtcdb.database import Database

db = Database.load()           # all 841 codes
rec = db.get("P0A7F")          # DtcRecord(code, name, category, in_17obdg01, gm_note)
db.by_category("powertrain")   # list[DtcRecord]
db.in_17obdg01()               # the documented-present subset
```

## Provenance and scope

The DTC-name table is extracted from the owner's own app build with `tools/extract_dtc_table.py`
(run in isolated mode, APK passed as an argument); the APK stays outside this repository. Only DTC
code/description strings are shipped — no VIN, order id, or other owner data. The cross-reference and
the aggregate counts come from `volt` `docs/GM-DTC-REFERENCE.md` (read-only). See `docs/sources.md`.

The DTC services are ReadDTCInformation (`0x19`) and ClearDiagnosticInformation (`0x14`) of
ISO 14229-1:2013; the two-byte DTC packing follows SAE J2012 / ISO 15031-6, which is **not** in
`primarysource`, so `model.encode`/`decode` are marked unverified (`docs/iso-map.md`).

This package is an offline reference. It opens no bus, sends no frame, and writes nothing to a
vehicle. Standard library only. Apache-2.0.
