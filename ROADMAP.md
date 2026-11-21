# Obligations and their evidence

Every obligation `gmdtcdb` has taken on, with an honest status against the code.

**The honesty rule:** a row reads `[ok]` only when the test named in its Evidence cell exists and would fail if the
behaviour regressed. `tests/test_roadmap_rows.py` resolves every `[ok]` row's test and every callable the matrix
names.

Legend: `[ok]` implemented and pinned by a named test — `[part]` partial, what is missing stated — `[ ]` not built —
`[no]` deliberate non-goal, with the reason.

The DTC-name table is extracted from the third-party Voltage app's `classes.dex`; the cross-reference and the
aggregate counts come from `volt` `docs/GM-DTC-REFERENCE.md` (read-only). The two-byte DTC packing follows SAE J2012
/ ISO 15031-6, neither of which is in `primarysource`, so it is marked unverified (`docs/iso-map.md`).

## 1. Matrix

### The DTC format model

| Id | Obligation | Spec | Status | Evidence |
|---|---|---|---|---|
| `gd.model.category` | `model.category_of()` maps the leading letter to powertrain/chassis/body/network | SAE J2012 convention | `[ok]` | `tests/test_model.py::test_category_from_leading_letter` |
| `gd.model.validate` | `model.is_display_code()` accepts a well-formed code and rejects a malformed one | SAE J2012 convention | `[ok]` | `tests/test_model.py::test_is_display_code` |
| `gd.model.encode` | `model.encode()` packs a display code to its two on-wire bytes (unverified format) | SAE J2012 / ISO 15031-6 | `[ok]` | `tests/test_model.py::test_encode_matches_the_conventional_packing` |
| `gd.model.decode` | `model.decode()` unpacks two on-wire bytes, inverting `encode()` for every code | SAE J2012 / ISO 15031-6 | `[ok]` | `tests/test_model.py::test_encode_decode_round_trips_every_code` |
| `gd.model.services` | `model.category_of()` sits beside the ISO 14229-1 `0x19`/`0x14` DTC service ids | ISO 14229-1:2013 §11.3/§11.2 | `[ok]` | `tests/test_model.py::test_the_dtc_service_ids_are_the_iso_14229_values` |

### The dataset and its query interface

| Id | Obligation | Spec | Status | Evidence |
|---|---|---|---|---|
| `gd.db.load` | `database.Database.load()` loads all 841 app DTC-name codes from the packaged data file | app `classes.dex` | `[ok]` | `tests/test_database.py::test_the_full_table_loads_all_841_codes` |
| `gd.db.get` | `database.Database.get()` joins name, category and 17OBDG01 coverage for one code | app table + 17OBDG01 | `[ok]` | `tests/test_database.py::test_get_joins_name_category_and_coverage` |
| `gd.db.unknown` | `database.Database.get()` returns `None` coverage for a code the cross-reference does not document | GM-DTC-REFERENCE.md | `[ok]` | `tests/test_database.py::test_a_code_not_in_the_crossref_has_unknown_coverage` |
| `gd.db.category` | `database.Database.by_category()` returns each category and the per-prefix counts match the source | GM-DTC-REFERENCE.md | `[ok]` | `tests/test_database.py::test_by_category_counts_match_the_source_totals` |
| `gd.db.obdg01` | `database.Database.in_17obdg01()` returns exactly the documented-present subset | GM-DTC-REFERENCE.md | `[ok]` | `tests/test_database.py::test_in_17obdg01_returns_only_documented_present` |
| `gd.db.join` | `database.Database.get()` confirms every cross-reference code exists in the name table | app table + GM-DTC-REFERENCE.md | `[ok]` | `tests/test_database.py::test_every_crossref_code_exists_in_the_name_table` |

### The sourced counts and the data file

| Id | Obligation | Spec | Status | Evidence |
|---|---|---|---|---|
| `gd.counts.app` | `crossref.app_counts()` returns the documented app per-prefix totals, which the shipped data file also carries (841: P309/B139/C63/U330) | GM-DTC-REFERENCE.md | `[ok]` | `tests/test_counts.py::test_the_shipped_data_file_has_the_documented_per_prefix_counts` |
| `gd.counts.obdg01` | `crossref.obdg01_counts()` returns the documented 1589 17OBDG01 fault codes (P1442/C80/U64/B3) | GM-DTC-REFERENCE.md | `[ok]` | `tests/test_counts.py::test_the_17obdg01_count_constants_are_internally_consistent` |
| `gd.counts.both` | `crossref.in_both_counts()` returns the documented 338 codes present in both sources (P269/U49/C20) | GM-DTC-REFERENCE.md | `[ok]` | `tests/test_counts.py::test_the_in_both_count_constants_are_internally_consistent` |
| `gd.data.clean` | `database.Database.load()` builds the dataset from a data file of DTC strings only — no VIN, email or phone | privacy boundary | `[ok]` | `tests/test_counts.py::test_the_data_file_carries_no_owner_identifiers` |
| `gd.extract.entry` | `dexextract.parse_entries()` reads each `CODE;DESCRIPTION` from the packed pool string, taking the semicolon-terminated code in a shared group | app `classes.dex` | `[ok]` | `tests/test_extract.py::test_parse_entries_takes_the_semicolon_terminated_code_in_a_shared_group` |

### The command line

| Id | Obligation | Spec | Status | Evidence |
|---|---|---|---|---|
| `gd.cli.get` | `cli.main()` `get` prints an entry's name, category and 17OBDG01 coverage | — | `[ok]` | `tests/test_cli.py::test_get_prints_name_category_and_coverage` |
| `gd.cli.list` | `cli.main()` `list --category` filters and counts; `--in-17obdg01` keeps only present codes | — | `[ok]` | `tests/test_cli.py::test_list_filtered_to_17obdg01` |
| `gd.cli.counts` | `cli.main()` `counts` prints the dataset and the source aggregate totals | GM-DTC-REFERENCE.md | `[ok]` | `tests/test_cli.py::test_counts_reports_the_source_totals` |
| `gd.cli.codec` | `cli.main()` `encode`/`decode` round-trips a display code through its on-wire bytes | SAE J2012 / ISO 15031-6 | `[ok]` | `tests/test_cli.py::test_encode_and_decode_round_trip` |

## 2. Not built / deferred

- `gd.obdg01.full` — The exact per-code membership of all ~338 codes present in both sources. `[ ]` Only the
  spot-verified ~46-row subset in `volt` `docs/GM-DTC-REFERENCE.md` is documented one by one; the aggregate counts
  are known (`crossref.IN_BOTH_COUNTS`) but the full membership is not asserted. Closing it needs a code-level join
  of all 841 app codes against a parsed `17OBDG01 Hybrid Diagnostics` fault-code index (not yet extracted).
- `gd.obdg01.monitor` — The GM monitor strategy / malfunction criteria text per code, read from `17OBDG01` through
  the `primarysource` `gm_*` tools. `[ ]` Only a one-line gist is carried for the documented subset.
- `gd.format.verified` — Confirm `model.encode`/`decode` against SAE J2012 / ISO 15031-6. `[no]` for now: neither
  document is in `primarysource` (`iso_docs` lists 15031-3 only), so the packing stays marked unverified.
