# gmdtcdb roadmap

`gmdtcdb` is the full GM Diagnostic Trouble Code database for the Chevrolet Volt: the 841-code
DTC-name table extracted from the third-party Voltage app's `classes.dex`, joined to GM's
`17OBDG01 Hybrid Diagnostics` fault-code set, with a query interface and the DTC display/on-wire
format model. It is the DTC-database layer a live diagnostic tool consults; it opens no bus.

Rows are `Status | Obligation | Anchor | Test`, the grammar `projecthub sync` reads for Rust
projects. This repository is registered there as tooling, public at
<https://github.com/b1tninja-labs/gmdtcdb>, with `publish = false`.

Status:

- `[ok]` the named test exists and passed on 2026-11-21.
- `[open]` not built.
- `[no]` a deliberate non-goal until the named document is imported.

## The DTC format model

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [ok] | Map a DTC's leading letter to its category (P powertrain / C chassis / B body / U network) | `src/model.rs`; SAE J2012 convention | `model::category_from_leading_letter` |
| [ok] | Accept a well-formed display code and reject a malformed one, case-insensitively | `src/model.rs` | `model::is_display_code_is_case_insensitive`; `model::category_rejects_a_non_code` |
| [ok] | Pack a display code into its two on-wire bytes (conventional SAE J2012 / ISO 15031-6; unverified) | `docs/iso-map.md` | `model::encode_matches_the_conventional_packing`; `model::encode_rejects_an_unpackable_first_digit` |
| [ok] | Unpack two on-wire bytes, inverting `encode` for every code, and reject a non-two-byte input | `docs/iso-map.md` | `model::encode_decode_round_trips_every_code`; `model::decode_requires_two_bytes` |
| [ok] | Name the ISO 14229-1 DTC service ids `0x19` ReadDTCInformation and `0x14` ClearDiagnosticInformation | `iso:14229-1@2013§11.3`, `iso:14229-1@2013§11.2`; `docs/iso-map.md` | `model::the_dtc_service_ids_are_the_iso_14229_values` |

## The dataset and its query interface

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [ok] | Load all 841 app DTC-name codes from the embedded `data/dtc_names.json` | `data/dtc_names.json` | `database::the_full_table_loads_all_841_codes` |
| [ok] | Join name, category and 17OBDG01 coverage for one code | `docs/GM-DTC-REFERENCE.md` (volt) | `database::get_joins_name_category_and_coverage` |
| [ok] | Resolve 17OBDG01 membership (`true`/`false`) for *every* code from the primary document, including a code co-documented without its own section — never guess | `data/obdg01_members.json`; `17OBDG01 Hybrid Diagnostics` | `database::a_code_absent_from_17obdg01_is_false_with_no_gist`; `database::a_co_documented_code_without_its_own_section_is_a_member` |
| [ok] | Return each category, and the per-prefix counts match the documented source | `docs/GM-DTC-REFERENCE.md` (volt) | `database::by_category_counts_match_the_source_totals` |
| [ok] | Return every code present in 17OBDG01 (the full both-count) and the rest as absent | `data/obdg01_members.json` | `database::in_17obdg01_returns_every_member_and_matches_the_both_count`; `database::not_in_17obdg01_is_the_rest_of_the_table` |
| [ok] | Keep the spot-verified gist subset in step with the derived membership | `src/crossref.rs` | `database::the_crossref_gist_subset_agrees_with_membership` |

## The sourced counts and the embedded data

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [ok] | Carry the documented app counts (841: P309/B139/C63/U330); the embedded file matches | `docs/GM-DTC-REFERENCE.md` (volt) | `counts::the_embedded_data_file_has_the_documented_per_prefix_counts`; `counts::the_app_count_constants_are_internally_consistent` |
| [ok] | Record the 17OBDG01 fault-code count (1589) and the both-sources count (338) | `docs/GM-DTC-REFERENCE.md` (volt); reproduced from `17OBDG01` by `tools/extract_obdg01_membership.py` | `counts::the_17obdg01_count_constants_are_internally_consistent`; `counts::the_in_both_count_constants_are_internally_consistent` |
| [ok] | The embedded membership file is the 338 both-count codes, each a display code in the app table | `data/obdg01_members.json` | `counts::the_embedded_membership_file_matches_the_in_both_counts`; `counts::every_membership_code_is_a_display_code_in_the_name_table` |
| [ok] | Carry a GM monitor gist per member, from 17OBDG01's `Monitor Strategy Description`, for member codes only and with no owner data | `data/obdg01_notes.json`; `17OBDG01 Hybrid Diagnostics` | `counts::the_embedded_notes_are_member_gists_only`; `database::a_member_without_a_curated_gist_gets_the_gm_extracted_note` |
| [ok] | The embedded data carries DTC strings only — no VIN, email or phone | privacy boundary | `counts::the_data_file_carries_no_owner_identifiers` |

## The command line

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [ok] | Render one DTC's name, category and 17OBDG01 coverage (`get`) | `src/cli.rs` | `cli::format_record_prints_name_category_and_coverage`; `cli::format_record_marks_an_absent_code_without_a_gist` |
| [ok] | List codes, filterable by category with a count, and by 17OBDG01 presence (`list`) | `src/cli.rs` | `cli::format_list_by_category_counts`; `cli::format_list_filtered_to_17obdg01_has_no_absent_or_unknown_rows` |
| [ok] | Print the dataset totals beside the documented source aggregate counts (`counts`) | `docs/GM-DTC-REFERENCE.md` (volt) | `cli::format_counts_reports_the_source_totals` |

## Not built / deferred

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [open] | Carry GM's *full* per-code monitor criteria (malfunction criteria, thresholds, enable conditions) beyond the one-line gist; and a gist for the ~52 members neither source covers | `17OBDG01 Hybrid Diagnostics` | none |
| [no] | Confirm `encode`/`decode` against SAE J2012 / ISO 15031-6: neither document is in `primarysource`, so the packing stays marked unverified | `docs/iso-map.md` | none |
