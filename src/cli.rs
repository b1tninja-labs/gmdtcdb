//! Rendering helpers for the `gmdtcdb` command line.
//!
//! These are pure functions that turn a query over the [`Database`] into the text the binary
//! prints, kept here so they can be tested without spawning a process.

use crate::crossref;
use crate::database::{Database, DtcRecord};
use crate::model::Category;

/// The one-character flag for a record's 17OBDG01 coverage (`Y` / `-` / `?`).
#[must_use]
pub fn coverage_flag(record: &DtcRecord) -> char {
    match record.in_17obdg01 {
        Some(true) => 'Y',
        Some(false) => '-',
        None => '?',
    }
}

/// The detailed rendering of one record, as `gmdtcdb get` prints it.
#[must_use]
pub fn format_record(record: &DtcRecord) -> String {
    let coverage = match record.in_17obdg01 {
        Some(true) => "in 17OBDG01",
        Some(false) => "not in 17OBDG01",
        None => "17OBDG01 membership not documented",
    };
    let mut out = format!(
        "{}  {}\n  category: {}\n  {}",
        record.code, record.name, record.category, coverage
    );
    if !record.gm_note.is_empty() {
        out.push_str("\n  GM monitor: ");
        out.push_str(&record.gm_note);
    }
    out
}

/// A one-line summary of one record, as `gmdtcdb list` prints it.
#[must_use]
pub fn format_list_line(record: &DtcRecord) -> String {
    format!(
        "{}  [{}]  {}",
        record.code,
        coverage_flag(record),
        record.name
    )
}

/// The full `gmdtcdb list` output: one line per matching record, then a count footer.
#[must_use]
pub fn format_list(db: &Database, category: Option<Category>, only_obdg01: bool) -> String {
    let mut lines = Vec::new();
    for record in db.iter() {
        if let Some(cat) = category {
            if record.category != cat {
                continue;
            }
        }
        if only_obdg01 && record.in_17obdg01 != Some(true) {
            continue;
        }
        lines.push(format_list_line(record));
    }
    let count = lines.len();
    lines.push("--".to_owned());
    lines.push(format!("{count} codes"));
    lines.join("\n")
}

/// Render a per-prefix count array as `{P: n, B: n, ...}`.
fn render_counts(counts: &[crossref::PrefixCount]) -> String {
    let body: Vec<String> = counts
        .iter()
        .map(|(letter, n)| format!("{letter}: {n}"))
        .collect();
    format!("{{{}}}", body.join(", "))
}

/// The `gmdtcdb counts` output: the dataset totals beside the documented source aggregate counts.
#[must_use]
pub fn format_counts(db: &Database) -> String {
    let by_cat = db.counts_by_category();
    let per_cat = format!(
        "{{P: {}, B: {}, C: {}, U: {}}}",
        by_cat[&Category::Powertrain],
        by_cat[&Category::Body],
        by_cat[&Category::Chassis],
        by_cat[&Category::Network]
    );
    format!(
        "app DTC-name table: {} codes {per_cat}\n  documented present in 17OBDG01: {}\n  documented absent from 17OBDG01: {}\n--\napp table per prefix (source): {} {}\n17OBDG01 fault codes (source): {} {}\nin both sources (source): {} {}",
        db.len(),
        db.in_17obdg01().len(),
        db.not_in_17obdg01().len(),
        crossref::APP_DTC_TOTAL,
        render_counts(&crossref::APP_DTC_COUNTS),
        crossref::OBDG01_FAULT_CODE_TOTAL,
        render_counts(&crossref::OBDG01_FAULT_CODE_COUNTS),
        crossref::IN_BOTH_TOTAL,
        render_counts(&crossref::IN_BOTH_COUNTS),
    )
}
