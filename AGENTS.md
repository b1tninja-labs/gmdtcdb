# Instructions for coding agents

`gmdtcdb` is the full GM Diagnostic Trouble Code database for the Chevrolet Volt: the 841-code
DTC-name table from the third-party Voltage app joined to GM's `17OBDG01 Hybrid Diagnostics`
fault-code set, with a query interface and the DTC display/on-wire format model. `PLAN.md` says what
is in this slice, `ROADMAP.md` is the work queue, and `docs/sources.md` records where the data came
from. This file takes precedence over `D:\code\AGENTS.md` for work in this project.

## Commands

Run from this directory, never from `D:\code`:

    python -m pytest -q
    python -m ruff format gmdtcdb tests
    python -m ruff check gmdtcdb tests
    python -m mypy gmdtcdb
    python -O -m pytest -q

Use the pinned toolchain in `projecthub/src/projecthub/shells/requirements-dev.txt` when it is
installed. The `tools/` extractor is excluded from the gates (it needs the owner's APK); run it with
`python -I tools/extract_dtc_table.py <base.apk> gmdtcdb/data/dtc_names.json`.

## Invariants

1. **The matrix and the code agree.** A row is `[ok]` only when it names a callable and a test that
   exists. `tests/test_roadmap_rows.py` checks it.
2. **The dataset is extracted, not invented.** `data/dtc_names.json` is the app's own `classes.dex`
   string table, reproduced by `tools/extract_dtc_table.py`. Its row count and per-prefix counts are
   asserted against the documented 841 (`tests/test_counts.py`). Do not hand-edit a code or a
   description into the data file; re-run the extractor. Do not fabricate a code `17OBDG01` membership
   the source does not document — leave it `None`.
3. **No owner personal data.** DTC code/description strings only. No VIN, order id, phone, email or
   vehicle id enters this tree; a test enforces it. The APK stays outside the repository and is read
   in isolated mode (`python -I`) with the path passed as an argument.
4. **Protocol wording comes from `primarysource`, never memory.** The DTC services `0x19` / `0x14`
   are ISO 14229-1:2013 (§11.3 / §11.2); record citations in `docs/iso-map.md`. The two-byte DTC
   packing (SAE J2012 / ISO 15031-6) is not in `primarysource`, so `model.encode`/`decode` are marked
   unverified in the code and in `docs/iso-map.md`; do not present it as confirmed.
5. **No vehicle I/O; no dependency on `udsdiag`.** This package opens no bus and writes nothing. It
   mirrors the DTC-format model independently rather than importing the sibling. Standard library
   only. Python 3.12+, `from __future__ import annotations`, `collections.abc`, `X | None`,
   `datetime.UTC`.
