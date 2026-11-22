//! The aggregate counts and the shipped data file match the documented source.
//!
//! The per-prefix totals come from `volt` `docs/GM-DTC-REFERENCE.md` ("Confidence and coverage").
//! This asserts both the constants and the embedded data file against them, so the dataset can
//! never silently drift from the source.

use std::collections::BTreeMap;

use gmdtcdb::crossref;
use gmdtcdb::model;

const DTC_NAMES_JSON: &str = include_str!("../data/dtc_names.json");
const OBDG01_MEMBERS_JSON: &str = include_str!("../data/obdg01_members.json");
const OBDG01_NOTES_JSON: &str = include_str!("../data/obdg01_notes.json");

fn name_table() -> BTreeMap<String, String> {
    serde_json::from_str(DTC_NAMES_JSON).expect("data/dtc_names.json is a string map")
}

fn members() -> Vec<String> {
    serde_json::from_str(OBDG01_MEMBERS_JSON).expect("data/obdg01_members.json is a string array")
}

fn notes() -> BTreeMap<String, String> {
    serde_json::from_str(OBDG01_NOTES_JSON).expect("data/obdg01_notes.json is a string map")
}

fn total(counts: &[crossref::PrefixCount]) -> u32 {
    counts.iter().map(|(_, n)| n).sum()
}

#[test]
fn the_app_count_constants_are_internally_consistent() {
    assert_eq!(total(&crossref::APP_DTC_COUNTS), crossref::APP_DTC_TOTAL);
    assert_eq!(crossref::APP_DTC_TOTAL, 841);
    assert_eq!(
        crossref::APP_DTC_COUNTS,
        [('P', 309), ('B', 139), ('C', 63), ('U', 330)]
    );
}

#[test]
fn the_17obdg01_count_constants_are_internally_consistent() {
    assert_eq!(
        total(&crossref::OBDG01_FAULT_CODE_COUNTS),
        crossref::OBDG01_FAULT_CODE_TOTAL
    );
    assert_eq!(crossref::OBDG01_FAULT_CODE_TOTAL, 1589);
    assert_eq!(
        crossref::OBDG01_FAULT_CODE_COUNTS,
        [('P', 1442), ('C', 80), ('U', 64), ('B', 3)]
    );
}

#[test]
fn the_in_both_count_constants_are_internally_consistent() {
    assert_eq!(total(&crossref::IN_BOTH_COUNTS), crossref::IN_BOTH_TOTAL);
    assert_eq!(crossref::IN_BOTH_TOTAL, 338);
    assert_eq!(
        crossref::IN_BOTH_COUNTS,
        [('P', 269), ('U', 49), ('C', 20), ('B', 0)]
    );
}

#[test]
fn the_embedded_data_file_has_the_documented_row_count() {
    assert_eq!(name_table().len(), crossref::APP_DTC_TOTAL as usize);
}

#[test]
fn the_embedded_membership_file_matches_the_in_both_counts() {
    let members = members();
    assert_eq!(members.len(), crossref::IN_BOTH_TOTAL as usize);
    for (letter, expected) in crossref::IN_BOTH_COUNTS {
        let got = members.iter().filter(|c| c.starts_with(letter)).count();
        assert_eq!(got, expected as usize, "prefix {letter}");
    }
}

#[test]
fn the_embedded_notes_are_member_gists_only() {
    let members: std::collections::BTreeSet<String> = members().into_iter().collect();
    let notes = notes();
    assert!(!notes.is_empty());
    for (code, text) in &notes {
        assert!(members.contains(code), "note for a non-member: {code}");
        assert!(!text.trim().is_empty(), "empty note: {code}");
        // GM monitor text only — no owner identifiers.
        assert!(!text.contains('@'), "e-mail-like value in {code}: {text:?}");
        let longest_digit_run = text
            .split(|c: char| !c.is_ascii_digit())
            .map(str::len)
            .max()
            .unwrap_or(0);
        assert!(
            longest_digit_run < 7,
            "id-like digit run in {code}: {text:?}"
        );
    }
}

#[test]
fn every_membership_code_is_a_display_code_in_the_name_table() {
    // The membership list is the app codes present in 17OBDG01: each must be a well-formed display
    // code the app table actually ships, sorted and unique.
    let table = name_table();
    let members = members();
    let mut previous: Option<&String> = None;
    for code in &members {
        assert!(model::is_display_code(code), "not a display code: {code}");
        assert!(table.contains_key(code), "not in the app table: {code}");
        if let Some(prev) = previous {
            assert!(prev < code, "members not sorted/unique at {code}");
        }
        previous = Some(code);
    }
}

#[test]
fn the_embedded_data_file_has_the_documented_per_prefix_counts() {
    let table = name_table();
    for (letter, expected) in crossref::APP_DTC_COUNTS {
        let got = table.keys().filter(|code| code.starts_with(letter)).count();
        assert_eq!(got, expected as usize, "prefix {letter}");
    }
}

#[test]
fn every_data_file_key_is_a_well_formed_display_code() {
    let bad: Vec<String> = name_table()
        .into_keys()
        .filter(|code| !model::is_display_code(code))
        .collect();
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn the_data_file_carries_no_owner_identifiers() {
    // Only DTC code/description strings belong here: no VIN, email, or phone number.
    for description in name_table().values() {
        assert!(
            !description.contains('@'),
            "e-mail-like value: {description:?}"
        );
        let longest_digit_run = description
            .split(|c: char| !c.is_ascii_digit())
            .map(str::len)
            .max()
            .unwrap_or(0);
        assert!(
            longest_digit_run < 7,
            "phone/id-like digit run: {description:?}"
        );
        let longest_vin_run = description
            .split(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit()))
            .map(str::len)
            .max()
            .unwrap_or(0);
        assert!(longest_vin_run < 17, "VIN-like token: {description:?}");
    }
}
