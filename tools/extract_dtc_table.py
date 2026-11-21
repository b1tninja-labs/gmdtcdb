"""Regenerate data/dtc_names.json from the Voltage app's classes.dex.

The third-party Voltage app (``io.tripovan.voltage`` v2.3.0) ships its GM DTC-name table as a
single newline-delimited string constant in the DEX string pool, each entry ``CODE;DESCRIPTION``.
This standalone script parses the DEX string pool (string_ids -> string_data_item: a ULEB128
length then NUL-terminated MUTF-8), finds every ``CODE;DESCRIPTION`` entry, and writes them as
JSON for the crate to embed.

It is not part of the Rust crate; it is the provenance tool. Run it in isolated mode, passing the
APK (untrusted owner material, kept out of this repository) and the output path as arguments::

    python -I tools/extract_dtc_table.py D:/Research/voltage/installed-2.3.0/base.apk data/dtc_names.json

Only DTC code/description strings are emitted; no VIN, order id, or other owner data is read or
written. The run prints the per-prefix totals, which must match the counts documented in volt
docs/GM-DTC-REFERENCE.md (841 total: P 309, B 139, C 63, U 330).
"""

from __future__ import annotations

import json
import re
import struct
import sys
import zipfile

# A DTC name entry: a display code, ';', then its description up to the newline that separates
# entries. Some rows are packed as a shared-description group ("C0010 C0019 ... C001D;<desc>"); only
# the semicolon-terminated code is the named entry, which reproduces the documented 841-code total.
ENTRY_RE = re.compile(r"([PBCU][0-9A-F]{4});([^\n]*)")


def read_uleb128(buf: bytes, pos: int) -> tuple[int, int]:
    result = 0
    shift = 0
    while True:
        byte = buf[pos]
        pos += 1
        result |= (byte & 0x7F) << shift
        if not byte & 0x80:
            return result, pos
        shift += 7


def dex_strings(dex: bytes) -> list[str]:
    """Every string in a DEX file's string pool, decoded from MUTF-8."""
    if dex[:4] != b"dex\n":
        raise ValueError("not a DEX file")
    (string_ids_size,) = struct.unpack_from("<I", dex, 56)
    (string_ids_off,) = struct.unpack_from("<I", dex, 60)
    out: list[str] = []
    for i in range(string_ids_size):
        (data_off,) = struct.unpack_from("<I", dex, string_ids_off + i * 4)
        _utf16_len, pos = read_uleb128(dex, data_off)
        end = dex.index(b"\x00", pos)
        try:
            # DTC descriptions are plain ASCII/Latin; MUTF-8 diverges from UTF-8 only for NUL and
            # supplementary chars, so a decode failure is never a DTC entry.
            out.append(dex[pos:end].decode("utf-8"))
        except UnicodeDecodeError:
            continue
    return out


def extract(apk_path: str) -> dict[str, str]:
    """The sorted ``code -> description`` DTC-name table from an APK's ``classes.dex``."""
    with zipfile.ZipFile(apk_path) as archive:
        dex = archive.read("classes.dex")
    table: dict[str, str] = {}
    for pool_string in dex_strings(dex):
        for match in ENTRY_RE.finditer(pool_string):
            code, description = match.group(1), match.group(2).strip()
            if code not in table:
                table[code] = description
    return dict(sorted(table.items()))


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print(__doc__)
        return 2
    table = extract(argv[1])
    with open(argv[2], "w", encoding="utf-8", newline="\n") as handle:
        json.dump(table, handle, ensure_ascii=False, indent=1, sort_keys=True)
        handle.write("\n")
    counts = {letter: sum(1 for code in table if code[0] == letter) for letter in "PBCU"}
    print(f"wrote {len(table)} codes to {argv[2]}: " + " ".join(f"{k}={v}" for k, v in counts.items()))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
