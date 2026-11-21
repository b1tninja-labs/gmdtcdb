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
    assert_eq!(record.in_17obdg01, Some(true));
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
fn a_code_not_in_the_crossref_has_unknown_coverage() {
    // Present in the app name table but not individually documented against 17OBDG01.
    let db = Database::load();
    let record = db.get("B0013").unwrap();
    assert_eq!(record.in_17obdg01, None);
    assert_eq!(record.gm_note, "");
}

#[test]
fn a_documented_absent_code_is_false() {
    let db = Database::load();
    assert_eq!(db.get("U0184").unwrap().in_17obdg01, Some(false));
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
fn in_17obdg01_returns_only_documented_present() {
    let db = Database::load();
    let present = db.in_17obdg01();
    assert_ne!(present.len(), 0);
    assert!(present.iter().all(|r| r.in_17obdg01 == Some(true)));
    let expected = crossref::CROSSREF.iter().filter(|r| r.1).count();
    assert_eq!(present.len(), expected);
}

#[test]
fn not_in_17obdg01_returns_only_documented_absent() {
    let db = Database::load();
    let absent = db.not_in_17obdg01();
    assert!(absent.iter().all(|r| r.in_17obdg01 == Some(false)));
    let expected = crossref::CROSSREF.iter().filter(|r| !r.1).count();
    assert_eq!(absent.len(), expected);
}

#[test]
fn every_crossref_code_exists_in_the_name_table() {
    // The documented subset must not reference a code the app table does not ship.
    let db = Database::load();
    let missing: Vec<&str> = crossref::CROSSREF
        .iter()
        .map(|r| r.0)
        .filter(|c| db.get(c).is_none())
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}
