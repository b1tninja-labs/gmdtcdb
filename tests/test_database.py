"""The dataset loader and its query interface."""

from __future__ import annotations

import pytest

from gmdtcdb import crossref
from gmdtcdb.database import Database


@pytest.fixture(scope="module")
def db() -> Database:
    return Database.load()


def test_the_full_table_loads_all_841_codes(db: Database):
    assert len(db) == crossref.APP_DTC_TOTAL


def test_get_joins_name_category_and_coverage(db: Database):
    record = db.get("P0A7F")
    assert record is not None
    assert record.name == "Hybrid/EV Battery Pack"
    assert record.category == "powertrain"
    assert record.in_17obdg01 is True
    assert record.gm_note


def test_get_is_case_insensitive(db: Database):
    assert db.get("u0184") == db.get("U0184")


def test_a_code_outside_the_table_is_none(db: Database):
    assert db.get("P9999") is None


def test_a_code_not_in_the_crossref_has_unknown_coverage(db: Database):
    # Present in the app name table but not individually documented against 17OBDG01.
    record = db.get("B0013")
    assert record is not None
    assert record.in_17obdg01 is None
    assert record.gm_note == ""


def test_a_documented_absent_code_is_false(db: Database):
    record = db.get("U0184")
    assert record is not None
    assert record.in_17obdg01 is False


def test_by_category_counts_match_the_source_totals(db: Database):
    counts = db.counts_by_category()
    assert counts == {
        "powertrain": crossref.APP_DTC_COUNTS["P"],
        "body": crossref.APP_DTC_COUNTS["B"],
        "chassis": crossref.APP_DTC_COUNTS["C"],
        "network": crossref.APP_DTC_COUNTS["U"],
    }


def test_by_category_rejects_an_unknown_category(db: Database):
    with pytest.raises(ValueError, match="unknown category"):
        db.by_category("infotainment")


def test_in_17obdg01_returns_only_documented_present(db: Database):
    present = db.in_17obdg01()
    assert present
    assert all(record.in_17obdg01 is True for record in present)
    assert {r.code for r in present} == {row.code for row in crossref.CROSSREF if row.in_17obdg01}


def test_not_in_17obdg01_returns_only_documented_absent(db: Database):
    absent = db.not_in_17obdg01()
    assert all(record.in_17obdg01 is False for record in absent)
    assert {r.code for r in absent} == {row.code for row in crossref.CROSSREF if not row.in_17obdg01}


def test_every_crossref_code_exists_in_the_name_table(db: Database):
    # The documented subset must not reference a code the app table does not ship.
    missing = [row.code for row in crossref.CROSSREF if db.get(row.code) is None]
    assert not missing, missing
