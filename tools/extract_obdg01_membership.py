"""Regenerate data/obdg01_members.json: the app DTC codes present in GM 17OBDG01.

The dataset's 17OBDG01 membership join is *derived*, not hand-listed. GM's
``17OBDG01 Hybrid Diagnostics`` parameter file is served through the ``primarysource`` ``gm_*``
tools; its sha256-stamped extraction lives in the owner's local ``primarysource`` corpus at
``$PRIMARYSOURCE_HOME/gm/extracted/17OBDG01-hybrid.json`` (not committed). A code is a member when
its DTC token (letter + four hex digits) appears anywhere in that document's section titles or
bodies -- the same "distinct fault codes documented in 17OBDG01" criterion behind the 1589 / 338
aggregate counts in ``src/crossref.rs``. This script intersects that token set with the app's
841-code name table and writes the sorted membership list the crate embeds.

Run it in isolated mode, passing the extracted JSON (owner material, kept out of this repository),
the app name table, and the output path::

    python -I tools/extract_obdg01_membership.py \
        "$PRIMARYSOURCE_HOME/gm/extracted/17OBDG01-hybrid.json" \
        data/dtc_names.json data/obdg01_members.json

Only DTC code strings are emitted; no VIN, order id, or other owner data is read or written. The
run prints the distinct-token total and the per-prefix both-count, which must match the counts
documented in ``src/crossref.rs`` (1589 distinct 17OBDG01 tokens; 338 in both -- P 269, C 20,
U 49, B 0). If the source changes so they no longer match, the script exits non-zero.
"""

from __future__ import annotations

import json
import re
import sys

# The 2017 OBD Group 1 hybrid diagnostic parameter file, by content hash. Pinning the sha256 makes
# the derivation reproducible: a different file (another edition, a re-extraction) is rejected here
# rather than silently changing the membership list.
EXPECTED_SHA256 = "06db764eb3b5d83ad88425149d1a1f0567cc478e67c5d32ac369f25152604842"

# A DTC token: a display code as a whole word, so a code is not matched inside a longer identifier.
DTC_TOKEN = re.compile(r"\b([PBCU][0-9A-F]{4})\b")

# The documented aggregate the derivation must reproduce (src/crossref.rs; volt docs/GM-DTC-REFERENCE.md).
EXPECTED_DISTINCT_TOKENS = 1589
EXPECTED_IN_BOTH = {"P": 269, "C": 20, "U": 49, "B": 0}


def doc_tokens(extracted_path: str) -> set[str]:
    """Every distinct DTC token in the 17OBDG01 extraction's section titles and bodies."""
    with open(extracted_path, encoding="utf-8") as handle:
        doc = json.load(handle)
    if doc.get("sha256") != EXPECTED_SHA256:
        raise ValueError(
            f"unexpected source sha256 {doc.get('sha256')!r}; expected {EXPECTED_SHA256}"
        )
    tokens: set[str] = set()
    for section in doc["sections"]:
        text = f"{section.get('title') or ''}\n{section.get('text') or ''}"
        tokens.update(DTC_TOKEN.findall(text))
    return tokens


def main(argv: list[str]) -> int:
    if len(argv) != 4:
        print(__doc__)
        return 2
    tokens = doc_tokens(argv[1])
    with open(argv[2], encoding="utf-8") as handle:
        app_codes = set(json.load(handle))
    members = sorted(app_codes & tokens)

    counts = {letter: sum(1 for code in members if code[0] == letter) for letter in "PCUB"}
    if len(tokens) != EXPECTED_DISTINCT_TOKENS:
        print(f"distinct 17OBDG01 tokens {len(tokens)} != documented {EXPECTED_DISTINCT_TOKENS}")
        return 1
    if {k: counts[k] for k in EXPECTED_IN_BOTH} != EXPECTED_IN_BOTH:
        print(f"in-both per-prefix {counts} != documented {EXPECTED_IN_BOTH}")
        return 1

    with open(argv[3], "w", encoding="utf-8", newline="\n") as handle:
        json.dump(members, handle, ensure_ascii=False, indent=1)
        handle.write("\n")
    per_prefix = " ".join(f"{k}={counts[k]}" for k in "PCUB")
    print(
        f"wrote {len(members)} members to {argv[3]} "
        f"(17OBDG01 distinct tokens {len(tokens)}; in both {per_prefix})"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
