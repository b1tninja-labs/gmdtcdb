//! The `gmdtcdb` rendering helpers.

use gmdtcdb::model::Category;
use gmdtcdb::{Database, cli};

#[test]
fn format_record_prints_name_category_and_coverage() {
    let db = Database::load();
    let out = cli::format_record(db.get("P0A7F").unwrap());
    assert!(out.contains("Hybrid/EV Battery Pack"));
    assert!(out.contains("powertrain"));
    assert!(out.contains("in 17OBDG01"));
    assert!(out.contains("GM monitor:"));
}

#[test]
fn format_record_marks_a_documented_absent_code() {
    let db = Database::load();
    let out = cli::format_record(db.get("U0184").unwrap());
    assert!(out.contains("not in 17OBDG01"));
}

#[test]
fn format_record_marks_an_absent_code_without_a_gist() {
    let db = Database::load();
    let out = cli::format_record(db.get("B0013").unwrap());
    assert!(out.contains("not in 17OBDG01"));
    assert!(!out.contains("GM monitor:"));
}

#[test]
fn format_list_by_category_counts() {
    let db = Database::load();
    let out = cli::format_list(&db, Some(Category::Network), false);
    assert!(out.ends_with("330 codes"));
}

#[test]
fn format_list_filtered_to_17obdg01_has_no_absent_or_unknown_rows() {
    let db = Database::load();
    let out = cli::format_list(&db, None, true);
    assert!(!out.contains("[-]"));
    assert!(!out.contains("[?]"));
}

#[test]
fn format_counts_reports_the_source_totals() {
    let out = cli::format_counts(&Database::load());
    assert!(out.contains("841"));
    assert!(out.contains("1589"));
    assert!(out.contains("338"));
}
