"""Regenerate data/dtc_names.json from the Voltage app's classes.dex.

Thin command-line wrapper over :mod:`gmdtcdb.dexextract`. Run it in isolated mode,
passing the APK (untrusted owner material, kept out of this repository) and the output
path as arguments::

    python -I tools/extract_dtc_table.py D:/Research/voltage/installed-2.3.0/base.apk gmdtcdb/data/dtc_names.json

Only DTC code/description strings are emitted; no VIN, order id, or other owner data is
read or written. The run prints the per-prefix totals, which must match the counts
documented in volt docs/GM-DTC-REFERENCE.md (841 total: P 309, B 139, C 63, U 330).
"""

from __future__ import annotations

import json
import pathlib
import sys

# Make the sibling package importable when run from the project root with -I.
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))

from gmdtcdb import dexextract


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print(__doc__)
        return 2
    table = dexextract.extract(argv[1])
    with open(argv[2], "w", encoding="utf-8", newline="\n") as handle:
        json.dump(table, handle, ensure_ascii=False, indent=1, sort_keys=True)
        handle.write("\n")
    counts = {letter: sum(1 for code in table if code[0] == letter) for letter in "PBCU"}
    print(f"wrote {len(table)} codes to {argv[2]}: " + " ".join(f"{k}={v}" for k, v in counts.items()))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
