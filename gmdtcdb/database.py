"""The DTC dataset and its query interface.

:class:`Database` loads the full 841-code app DTC-name table from
``data/dtc_names.json`` and joins each code to the documented
:mod:`gmdtcdb.crossref` cross-reference (``in_17obdg01`` truth and a GM monitor gist).
Query by code, by category, or by presence in ``17OBDG01``.

``in_17obdg01`` is a tri-state: ``True`` / ``False`` where the code is in the
spot-verified subset, ``None`` where its membership is not individually documented
(the aggregate count is known — see :data:`gmdtcdb.crossref.IN_BOTH_COUNTS` — but not
the exact per-code membership). Nothing here is fabricated: a code is ``None`` rather
than guessed.
"""

from __future__ import annotations

import json
from collections.abc import Iterator
from dataclasses import dataclass
from importlib import resources

from gmdtcdb import crossref, model


@dataclass(frozen=True, slots=True)
class DtcRecord:
    """One joined record: the app name, its category, and its 17OBDG01 coverage."""

    code: str
    name: str
    category: str
    in_17obdg01: bool | None
    gm_note: str = ""


def _load_name_table() -> dict[str, str]:
    data = resources.files("gmdtcdb").joinpath("data/dtc_names.json").read_text(encoding="utf-8")
    table: dict[str, str] = json.loads(data)
    return table


class Database:
    """The full GM DTC database with a query interface."""

    def __init__(self, records: dict[str, DtcRecord]) -> None:
        self._by_code = records

    @classmethod
    def load(cls) -> Database:
        """Build the database from the packaged name table joined to the cross-reference."""
        records: dict[str, DtcRecord] = {}
        for code, name in _load_name_table().items():
            xref = crossref.CROSSREF_BY_CODE.get(code)
            records[code] = DtcRecord(
                code=code,
                name=name,
                category=model.category_of(code),
                in_17obdg01=None if xref is None else xref.in_17obdg01,
                gm_note="" if xref is None else xref.gm_note,
            )
        return cls(records)

    def __len__(self) -> int:
        return len(self._by_code)

    def __iter__(self) -> Iterator[DtcRecord]:
        return iter(self._by_code.values())

    def get(self, code: str) -> DtcRecord | None:
        """The record for a display code, or ``None`` if the table does not carry it."""
        return self._by_code.get(code.upper())

    def by_category(self, category: str) -> list[DtcRecord]:
        """Every record in a category (``powertrain`` / ``chassis`` / ``body`` / ``network``)."""
        if category not in model.CATEGORY.values():
            raise ValueError(f"unknown category: {category!r}")
        return [record for record in self._by_code.values() if record.category == category]

    def in_17obdg01(self) -> list[DtcRecord]:
        """Every record documented as present in GM's ``17OBDG01`` (``in_17obdg01 is True``)."""
        return [record for record in self._by_code.values() if record.in_17obdg01 is True]

    def not_in_17obdg01(self) -> list[DtcRecord]:
        """Every record documented as absent from ``17OBDG01`` (``in_17obdg01 is False``)."""
        return [record for record in self._by_code.values() if record.in_17obdg01 is False]

    def counts_by_category(self) -> dict[str, int]:
        """How many records fall in each category."""
        counts = dict.fromkeys(model.CATEGORY.values(), 0)
        for record in self._by_code.values():
            counts[record.category] += 1
        return counts
