//! The dataset loader and its query interface.

use gmdtcdb::Database;
use gmdtcdb::crossref;
use gmdtcdb::model::Category;

#[test]
fn the_full_table_loads_all_841_codes() {
    assert_eq!(Database::load().len(), crossref::APP_DTC_TOTAL as usize);
}

#[test]
fn get_joins_name_category_and_coverage() {
    let db = Database::load();
    let record = db.get("P0A7F").unwrap();
    assert_eq!(record.name, "Hybrid/EV Battery Pack");
    assert_eq!(record.category, Category::Powertrain);
    assert!(record.in_17obdg01);
    assert_ne!(record.gm_note, "");
}

#[test]
fn get_is_case_insensitive() {
    let db = Database::load();
    assert_eq!(db.get("u0184"), db.get("U0184"));
}

#[test]
fn a_code_outside_the_table_is_none() {
    assert!(Database::load().get("P9999").is_none());
}

#[test]
fn a_code_absent_from_17obdg01_is_false_with_no_gist() {
    // A body code: present in the app name table, not a fault code in the powertrain document.
    let db = Database::load();
    let record = db.get("B0013").unwrap();
    assert!(!record.in_17obdg01);
    assert_eq!(record.gm_note, "");
}

#[test]
fn a_documented_absent_code_is_false() {
    let db = Database::load();
    assert!(!db.get("U0184").unwrap().in_17obdg01);
}

#[test]
fn a_member_without_a_curated_gist_gets_the_gm_extracted_note() {
    // C0558 is a member not in the spot-verified CROSSREF: its gm_note is GM's own monitor text.
    let db = Database::load();
    let record = db.get("C0558").unwrap();
    assert!(record.in_17obdg01);
    assert!(
        record.gm_note.contains("Wheel Speed Sensor"),
        "{:?}",
        record.gm_note
    );
}

#[test]
fn a_co_documented_code_without_its_own_section_is_a_member() {
    // P0C04 has no summary-table section of its own in 17OBDG01, but its DTC token appears in the
    // document (inside a neighbouring section), so it is a member. Membership is "present in the
    // document", not "has its own section".
    assert!(Database::load().get("P0C04").unwrap().in_17obdg01);
}

#[test]
fn by_category_counts_match_the_source_totals() {
    let db = Database::load();
    let counts = db.counts_by_category();
    for (letter, expected) in crossref::APP_DTC_COUNTS {
        let category = match letter {
            'P' => Category::Powertrain,
            'B' => Category::Body,
            'C' => Category::Chassis,
            _ => Category::Network,
        };
        assert_eq!(
            counts[&category], expected as usize,
            "category for {letter}"
        );
        assert_eq!(db.by_category(category).len(), expected as usize);
    }
}

#[test]
fn in_17obdg01_returns_every_member_and_matches_the_both_count() {
    let db = Database::load();
    let present = db.in_17obdg01();
    assert!(present.iter().all(|r| r.in_17obdg01));
    // Every app code present in 17OBDG01 — the full intersection, not just the spot-verified subset.
    assert_eq!(present.len(), crossref::IN_BOTH_TOTAL as usize);
}

#[test]
fn not_in_17obdg01_is_the_rest_of_the_table() {
    let db = Database::load();
    let absent = db.not_in_17obdg01();
    assert!(absent.iter().all(|r| !r.in_17obdg01));
    let expected = (crossref::APP_DTC_TOTAL - crossref::IN_BOTH_TOTAL) as usize;
    assert_eq!(absent.len(), expected);
}

#[test]
fn membership_per_prefix_matches_the_sourced_both_counts() {
    let db = Database::load();
    for (letter, expected) in crossref::IN_BOTH_COUNTS {
        let got = db
            .in_17obdg01()
            .iter()
            .filter(|r| r.code.starts_with(letter))
            .count();
        assert_eq!(got, expected as usize, "prefix {letter}");
    }
}

#[test]
fn the_crossref_gist_subset_agrees_with_membership() {
    // Each spot-verified CROSSREF row must agree with the derived membership: a `true` row is a
    // member, a `false` row is not. This catches a gist drifting out of step with the primary join.
    let db = Database::load();
    for row in crossref::CROSSREF {
        let record = db
            .get(row.0)
            .unwrap_or_else(|| panic!("{} not in table", row.0));
        assert_eq!(record.in_17obdg01, row.1, "crossref {}", row.0);
    }
}
