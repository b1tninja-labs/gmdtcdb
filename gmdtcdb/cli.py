"""The ``gmdtcdb`` command line: a read-only query over the DTC database.

Every sub-command prints from the packaged dataset or converts a display code to/from
its two on-wire bytes. Nothing here opens a bus, sends a frame, or touches a vehicle.
"""

from __future__ import annotations

import argparse
from collections.abc import Sequence

from gmdtcdb import crossref, model
from gmdtcdb.database import Database


def _flag(in_17obdg01: bool | None) -> str:
    return {True: "Y", False: "-", None: "?"}[in_17obdg01]


def _cmd_get(args: argparse.Namespace) -> int:
    db = Database.load()
    record = db.get(args.code)
    if record is None:
        if model.is_display_code(args.code):
            print(f"{args.code.upper()}: not in the app DTC-name table ({model.category_of(args.code)})")
            return 0
        print(f"{args.code!r}: not a DTC display code")
        return 2
    flag = {True: "in 17OBDG01", False: "not in 17OBDG01", None: "17OBDG01 membership not documented"}[
        record.in_17obdg01
    ]
    print(f"{record.code}  {record.name}")
    print(f"  category: {record.category}")
    print(f"  {flag}")
    if record.gm_note:
        print(f"  GM monitor: {record.gm_note}")
    return 0


def _cmd_list(args: argparse.Namespace) -> int:
    db = Database.load()
    records = db.by_category(args.category) if args.category else list(db)
    if args.in_17obdg01:
        records = [r for r in records if r.in_17obdg01 is True]
    for record in records:
        print(f"{record.code}  [{_flag(record.in_17obdg01)}]  {record.name}")
    print("--")
    print(f"{len(records)} codes")
    return 0


def _cmd_counts(_: argparse.Namespace) -> int:
    db = Database.load()
    print(f"app DTC-name table: {len(db)} codes {db.counts_by_category()}")
    print(f"  documented present in 17OBDG01: {len(db.in_17obdg01())}")
    print(f"  documented absent from 17OBDG01: {len(db.not_in_17obdg01())}")
    print("--")
    print(f"app table per prefix (source): {crossref.APP_DTC_TOTAL} {crossref.APP_DTC_COUNTS}")
    print(f"17OBDG01 fault codes (source): {crossref.OBDG01_FAULT_CODE_TOTAL} {crossref.OBDG01_FAULT_CODE_COUNTS}")
    print(f"in both sources (source): {crossref.IN_BOTH_TOTAL} {crossref.IN_BOTH_COUNTS}")
    return 0


def _cmd_encode(args: argparse.Namespace) -> int:
    print(model.encode(args.code).hex())
    return 0


def _cmd_decode(args: argparse.Namespace) -> int:
    raw = bytes.fromhex(args.hex.replace(" ", ""))
    print(model.decode(raw))
    return 0


def build_parser() -> argparse.ArgumentParser:
    """The argument parser for the ``gmdtcdb`` command."""
    parser = argparse.ArgumentParser(prog="gmdtcdb", description="Query the GM DTC database (offline).")
    sub = parser.add_subparsers(dest="command", required=True)

    p_get = sub.add_parser("get", help="look up one DTC by display code")
    p_get.add_argument("code", help="a DTC display code, e.g. P0A7F")
    p_get.set_defaults(func=_cmd_get)

    p_list = sub.add_parser("list", help="list codes, optionally filtered")
    p_list.add_argument("--category", choices=sorted(set(model.CATEGORY.values())), help="filter by category")
    p_list.add_argument("--in-17obdg01", action="store_true", help="only codes documented in 17OBDG01")
    p_list.set_defaults(func=_cmd_list)

    sub.add_parser("counts", help="show dataset and source aggregate counts").set_defaults(func=_cmd_counts)

    p_encode = sub.add_parser("encode", help="pack a display code to its two on-wire bytes (unverified format)")
    p_encode.add_argument("code", help="a DTC display code, e.g. P0A7F")
    p_encode.set_defaults(func=_cmd_encode)

    p_decode = sub.add_parser("decode", help="unpack two on-wire bytes to a display code (unverified format)")
    p_decode.add_argument("hex", help="two bytes, e.g. 0A7F")
    p_decode.set_defaults(func=_cmd_decode)

    return parser


def main(argv: Sequence[str] | None = None) -> int:
    """Run the ``gmdtcdb`` command line."""
    parser = build_parser()
    args = parser.parse_args(argv)
    func = args.func
    result: int = func(args)
    return result
