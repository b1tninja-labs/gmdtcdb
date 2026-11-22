//! The DTC dataset and its query interface.
//!
//! [`Database::load`] parses the full 841-code app DTC-name table embedded from
//! `data/dtc_names.json` and joins each code to its `17OBDG01` membership (embedded from
//! `data/obdg01_members.json`) and a GM monitor gist. Query by code, by category, or by presence in
//! `17OBDG01`.
//!
//! `in_17obdg01` is known for every code. The membership list is *derived from GM's
//! `17OBDG01 Hybrid Diagnostics` itself*: every app code whose DTC token appears in that document
//! (see [`crate::crossref`] and `tools/extract_obdg01_membership.py`), so the join is `true`/`false`
//! for all 841 codes rather than a spot-verified subset. Nothing is guessed. The `gm_note` gist is
//! the hand-verified [`crate::crossref::CROSSREF`] line where present, otherwise GM's own
//! `Monitor Strategy Description` extracted from `17OBDG01` (`data/obdg01_notes.json`); it covers
//! most members and is empty for the rest.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;

use crate::crossref;
use crate::model::{self, Category};

/// The embedded app DTC-name table (`code -> description`), extracted from the app's `classes.dex`.
const DTC_NAMES_JSON: &str = include_str!("../data/dtc_names.json");

/// The embedded `17OBDG01` membership list: the app codes present in GM's `17OBDG01 Hybrid
/// Diagnostics`, derived by `tools/extract_obdg01_membership.py`.
const OBDG01_MEMBERS_JSON: &str = include_str!("../data/obdg01_members.json");

/// The embedded per-code GM monitor gist (`code -> one-line description`), extracted from the
/// `Monitor Strategy Description` column of `17OBDG01` (see `docs/sources.md`). Covers most members;
/// a curated [`crate::crossref`] gist, where present, is preferred over it.
const OBDG01_NOTES_JSON: &str = include_str!("../data/obdg01_notes.json");

/// One joined record: the app name, its category, and its 17OBDG01 coverage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DtcRecord {
    /// The DTC display code (e.g. `P0A7F`).
    pub code: String,
    /// The app's name/description for the code.
    pub name: String,
    /// The category derived from the leading letter.
    pub category: Category,
    /// Whether GM's `17OBDG01 Hybrid Diagnostics` documents the code. Known for every code: the
    /// code's DTC token appears (`true`) or does not appear (`false`) in that document.
    pub in_17obdg01: bool,
    /// A one-line gist of the GM monitor: the hand-verified [`crate::crossref`] gist where present,
    /// otherwise GM's own `Monitor Strategy Description` extracted from `17OBDG01`. Empty for the
    /// minority of codes neither source covers.
    pub gm_note: String,
}

/// The full GM DTC database with a query interface.
#[derive(Debug, Clone)]
pub struct Database {
    by_code: BTreeMap<String, DtcRecord>,
}

impl Database {
    /// Build the database from the embedded name table joined to the cross-reference.
    ///
    /// # Panics
    /// Panics if the embedded `data/dtc_names.json` or `data/obdg01_notes.json` is not a JSON object
    /// of string values, `data/obdg01_members.json` is not a JSON array of strings, or a name-table
    /// key is not a well-formed DTC display code. All are impossible for the shipped data and are
    /// covered by tests; a panic here would mean a data file was corrupted.
    #[must_use]
    pub fn load() -> Self {
        let names: BTreeMap<String, String> =
            serde_json::from_str(DTC_NAMES_JSON).expect("embedded dtc_names.json is a string map");
        let members: BTreeSet<String> = serde_json::from_str(OBDG01_MEMBERS_JSON)
            .expect("embedded obdg01_members.json is a string array");
        let notes: BTreeMap<String, String> = serde_json::from_str(OBDG01_NOTES_JSON)
            .expect("embedded obdg01_notes.json is a string map");
        let xref: HashMap<&str, &crossref::CrossRef> =
            crossref::CROSSREF.iter().map(|row| (row.0, row)).collect();
        let mut by_code = BTreeMap::new();
        for (code, name) in names {
            let category = model::category_of(&code).expect("every embedded key is a display code");
            // Prefer the concise, hand-verified crossref gist; else the GM-extracted monitor note.
            let gm_note = xref
                .get(code.as_str())
                .map(|r| r.2.to_owned())
                .or_else(|| notes.get(&code).cloned())
                .unwrap_or_default();
            let record = DtcRecord {
                in_17obdg01: members.contains(&code),
                gm_note,
                category,
                code: code.clone(),
                name,
            };
            by_code.insert(code, record);
        }
        Self { by_code }
    }

    /// How many codes the database holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.by_code.len()
    }

    /// Whether the database is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.by_code.is_empty()
    }

    /// The record for a display code, or `None` if the table does not carry it. Case-insensitive.
    #[must_use]
    pub fn get(&self, code: &str) -> Option<&DtcRecord> {
        self.by_code.get(&code.to_ascii_uppercase())
    }

    /// Every record, ordered by code.
    pub fn iter(&self) -> impl Iterator<Item = &DtcRecord> {
        self.by_code.values()
    }

    /// Every record in a category.
    #[must_use]
    pub fn by_category(&self, category: Category) -> Vec<&DtcRecord> {
        self.by_code
            .values()
            .filter(|r| r.category == category)
            .collect()
    }

    /// Every record present in GM's `17OBDG01` (`in_17obdg01 == true`).
    #[must_use]
    pub fn in_17obdg01(&self) -> Vec<&DtcRecord> {
        self.by_code.values().filter(|r| r.in_17obdg01).collect()
    }

    /// Every record absent from `17OBDG01` (`in_17obdg01 == false`).
    #[must_use]
    pub fn not_in_17obdg01(&self) -> Vec<&DtcRecord> {
        self.by_code.values().filter(|r| !r.in_17obdg01).collect()
    }

    /// How many records fall in each category, keyed by category.
    #[must_use]
    pub fn counts_by_category(&self) -> BTreeMap<Category, usize> {
        let mut counts = BTreeMap::new();
        for category in [
            Category::Powertrain,
            Category::Chassis,
            Category::Body,
            Category::Network,
        ] {
            counts.insert(category, 0);
        }
        for record in self.by_code.values() {
            *counts.entry(record.category).or_insert(0) += 1;
        }
        counts
    }
}

impl<'a> IntoIterator for &'a Database {
    type Item = &'a DtcRecord;
    type IntoIter = std::collections::btree_map::Values<'a, String, DtcRecord>;

    fn into_iter(self) -> Self::IntoIter {
        self.by_code.values()
    }
}
