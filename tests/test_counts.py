"""The aggregate counts and the shipped data file match the documented source.

The per-prefix totals come from volt docs/GM-DTC-REFERENCE.md ("Confidence and
coverage"). This asserts both the constants and the extracted data file against them,
so the dataset can never silently drift from the source.
"""

from __future__ import annotations

import json
from importlib import resources

from gmdtcdb import crossref


def _name_table() -> dict[str, str]:
    text = resources.files("gmdtcdb").joinpath("data/dtc_names.json").read_text(encoding="utf-8")
    table: dict[str, str] = json.loads(text)
    return table


def test_the_app_count_constants_are_internally_consistent():
    assert sum(crossref.APP_DTC_COUNTS.values()) == crossref.APP_DTC_TOTAL
    assert crossref.APP_DTC_TOTAL == 841
    assert crossref.APP_DTC_COUNTS == {"P": 309, "B": 139, "C": 63, "U": 330}


def test_the_17obdg01_count_constants_are_internally_consistent():
    assert sum(crossref.OBDG01_FAULT_CODE_COUNTS.values()) == crossref.OBDG01_FAULT_CODE_TOTAL
    assert crossref.OBDG01_FAULT_CODE_TOTAL == 1589
    assert crossref.OBDG01_FAULT_CODE_COUNTS == {"P": 1442, "C": 80, "U": 64, "B": 3}


def test_the_in_both_count_constants_are_internally_consistent():
    assert sum(crossref.IN_BOTH_COUNTS.values()) == crossref.IN_BOTH_TOTAL
    assert crossref.IN_BOTH_TOTAL == 338
    assert crossref.IN_BOTH_COUNTS == {"P": 269, "U": 49, "C": 20, "B": 0}


def test_the_shipped_data_file_has_the_documented_row_count():
    table = _name_table()
    assert len(table) == crossref.APP_DTC_TOTAL


def test_the_shipped_data_file_has_the_documented_per_prefix_counts():
    table = _name_table()
    counts = {letter: sum(1 for code in table if code[0] == letter) for letter in "PBCU"}
    assert counts == crossref.APP_DTC_COUNTS


def test_every_data_file_key_is_a_well_formed_display_code():
    from gmdtcdb import model

    bad = [code for code in _name_table() if not model.is_display_code(code)]
    assert not bad, bad


def test_the_data_file_carries_no_owner_identifiers():
    # Only DTC code/description strings belong here: no VIN, order id, phone or email.
    import re

    blob = json.dumps(_name_table())
    assert not re.search(r"\b[A-HJ-NPR-Z0-9]{17}\b", blob)  # no 17-char VIN
    assert "@" not in blob
    assert not re.search(r"\b\d{3}[-.]\d{3}[-.]\d{4}\b", blob)  # no phone number
