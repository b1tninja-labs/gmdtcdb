"""The DTC-table extraction logic (gmdtcdb.dexextract).

The full run needs the owner's APK, which is not in this tree, so it is not exercised
here. This pins the entry-parsing that turns the packed, newline-delimited string
constant into ``code -> description`` pairs — the step that decides the row count —
against a synthetic sample shaped like the real pool string.
"""

from __future__ import annotations

from gmdtcdb import dexextract


def test_parse_entries_reads_each_code_description_pair():
    pool = "U0184;Lost Communication With Radio\nP0A7F;Hybrid/EV Battery Pack"
    assert dexextract.parse_entries(pool) == {
        "U0184": "Lost Communication With Radio",
        "P0A7F": "Hybrid/EV Battery Pack",
    }


def test_parse_entries_stops_the_description_at_the_newline():
    pool = "P1101;Intake Air Flow System Performance\nP2097;Post Catalyst Fuel Trim System"
    assert dexextract.parse_entries(pool)["P1101"] == "Intake Air Flow System Performance"


def test_parse_entries_takes_the_semicolon_terminated_code_in_a_shared_group():
    # The app packs some rows as "C0010 C0019 C001C or C001D;<shared description>".
    # Only the semicolon-terminated code is a name entry; the leading bare codes are not.
    pool = "C0010 C0019 C001C or C001D;Inlet Control/Outlet Control"
    assert list(dexextract.parse_entries(pool)) == ["C001D"]


def test_parse_entries_ignores_a_bare_code_list_without_a_description():
    assert dexextract.parse_entries("P0AA1 P0AA4 P0AA6") == {}


def test_dex_strings_rejects_a_non_dex_buffer():
    import pytest

    with pytest.raises(ValueError, match="not a DEX"):
        dexextract.dex_strings(b"PK\x03\x04not a dex")
