"""Read the DTC-name table out of the Voltage app's ``classes.dex``.

The third-party app (``io.tripovan.voltage`` v2.3.0) ships its GM DTC-name table as a
single newline-delimited string constant in the DEX string pool, each entry
``CODE;DESCRIPTION``. This module parses the DEX string pool and pulls those entries;
``tools/extract_dtc_table.py`` is the thin command-line wrapper that writes the result
to ``data/dtc_names.json``.

The APK is untrusted owner material kept outside the repository, so :func:`extract`
takes a path and reads nothing by import side effect. Only DTC code/description strings
are produced.
"""

from __future__ import annotations

import re
import struct
import zipfile

# A DTC name entry: a display code, ';', then its description up to the newline that
# separates entries inside the packed string constant. Some rows are packed as a
# shared-description group ("C0010 C0019 C001C or C001D;<desc>"); only the
# semicolon-terminated code (C001D) is the named entry, which is what reproduces the
# documented 841-code total.
ENTRY_RE = re.compile(r"([PBCU][0-9A-F]{4});([^\n]*)")


def parse_entries(pool_string: str) -> dict[str, str]:
    """Every ``code -> description`` entry packed into one string-pool string."""
    table: dict[str, str] = {}
    for match in ENTRY_RE.finditer(pool_string):
        code, description = match.group(1), match.group(2).strip()
        if code not in table:
            table[code] = description
    return table


def _read_uleb128(buf: bytes, pos: int) -> tuple[int, int]:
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
        _utf16_len, pos = _read_uleb128(dex, data_off)
        end = dex.index(b"\x00", pos)
        try:
            # DTC descriptions are plain ASCII; MUTF-8 diverges from UTF-8 only for NUL
            # and supplementary chars, so a decode failure is never a DTC entry.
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
        for code, description in parse_entries(pool_string).items():
            if code not in table:
                table[code] = description
    return dict(sorted(table.items()))
