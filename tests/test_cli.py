"""The ``gmdtcdb`` command line."""

from __future__ import annotations

import pytest

from gmdtcdb import cli


def test_get_prints_name_category_and_coverage(capsys: pytest.CaptureFixture[str]):
    assert cli.main(["get", "P0A7F"]) == 0
    out = capsys.readouterr().out
    assert "Hybrid/EV Battery Pack" in out
    assert "powertrain" in out
    assert "in 17OBDG01" in out


def test_get_marks_a_documented_absent_code(capsys: pytest.CaptureFixture[str]):
    assert cli.main(["get", "U0184"]) == 0
    assert "not in 17OBDG01" in capsys.readouterr().out


def test_get_marks_an_undocumented_code(capsys: pytest.CaptureFixture[str]):
    assert cli.main(["get", "B0013"]) == 0
    assert "membership not documented" in capsys.readouterr().out


def test_get_reports_a_code_absent_from_the_table(capsys: pytest.CaptureFixture[str]):
    assert cli.main(["get", "P9999"]) == 0
    assert "not in the app DTC-name table" in capsys.readouterr().out


def test_get_rejects_a_malformed_code(capsys: pytest.CaptureFixture[str]):
    assert cli.main(["get", "nope"]) == 2
    assert "not a DTC display code" in capsys.readouterr().out


def test_list_by_category_counts(capsys: pytest.CaptureFixture[str]):
    assert cli.main(["list", "--category", "network"]) == 0
    assert "330 codes" in capsys.readouterr().out


def test_list_filtered_to_17obdg01(capsys: pytest.CaptureFixture[str]):
    assert cli.main(["list", "--in-17obdg01"]) == 0
    out = capsys.readouterr().out
    assert "[-]" not in out
    assert "[?]" not in out


def test_counts_reports_the_source_totals(capsys: pytest.CaptureFixture[str]):
    assert cli.main(["counts"]) == 0
    out = capsys.readouterr().out
    assert "841" in out
    assert "1589" in out
    assert "338" in out


def test_encode_and_decode_round_trip(capsys: pytest.CaptureFixture[str]):
    assert cli.main(["encode", "P0A7F"]) == 0
    assert capsys.readouterr().out.strip() == "0a7f"
    assert cli.main(["decode", "0a7f"]) == 0
    assert capsys.readouterr().out.strip() == "P0A7F"
