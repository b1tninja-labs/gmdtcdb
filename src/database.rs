//! The DTC dataset and its query interface.
//!
//! [`Database::load`] parses the full 841-code app DTC-name table embedded from
//! `data/dtc_names.json` and joins each code to the documented [`crate::crossref`] cross-reference
//! (`17OBDG01` membership and a GM monitor gist). Query by code, by category, or by presence in
//! `17OBDG01`.
//!
//! `in_17obdg01` is tri-state: `Some(true)` / `Some(false)` where the code is in the spot-verified
//! subset, `None` where its membership is not individually documented (the aggregate count is known
//! — see [`crate::crossref::IN_BOTH_COUNTS`] — but not the exact per-code membership). Nothing here
//! is fabricated: a code is `None` rather than guessed.

use std::collections::BTreeMap;
use std::collections::HashMap;

use crate::crossref;
use crate::model::{self, Category};

/// The embedded app DTC-name table (`code -> description`), extracted from the app's `classes.dex`.
const DTC_NAMES_JSON: &str = include_str!("../data/dtc_names.json");

/// One joined record: the app name, its category, and its 17OBDG01 coverage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DtcRecord {
    /// The DTC display code (e.g. `P0A7F`).
    pub code: String,
    /// The app's name/description for the code.
    pub name: String,
    /// The category derived from the leading letter.
    pub category: Category,
    /// Whether GM's `17OBDG01` documents the code: `Some(true)`/`Some(false)` where spot-verified,
    /// `None` where membership is not individually documented.
    pub in_17obdg01: Option<bool>,
    /// A one-line gist of the GM monitor, for codes in the documented cross-reference subset.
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
    /// Panics if the embedded `data/dtc_names.json` is not a JSON object of string values or holds
    /// a key that is not a well-formed DTC display code. Both are impossible for the shipped data
    /// and are covered by tests; a panic here would mean the data file was corrupted.
    #[must_use]
    pub fn load() -> Self {
        let names: BTreeMap<String, String> =
            serde_json::from_str(DTC_NAMES_JSON).expect("embedded dtc_names.json is a string map");
        let xref: HashMap<&str, &crossref::CrossRef> =
            crossref::CROSSREF.iter().map(|row| (row.0, row)).collect();
        let mut by_code = BTreeMap::new();
        for (code, name) in names {
            let category = model::category_of(&code).expect("every embedded key is a display code");
            let row = xref.get(code.as_str());
            let record = DtcRecord {
                in_17obdg01: row.map(|r| r.1),
                gm_note: row.map_or_else(String::new, |r| r.2.to_owned()),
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

    /// Every record documented as present in GM's `17OBDG01` (`in_17obdg01 == Some(true)`).
    #[must_use]
    pub fn in_17obdg01(&self) -> Vec<&DtcRecord> {
        self.by_code
            .values()
            .filter(|r| r.in_17obdg01 == Some(true))
            .collect()
    }

    /// Every record documented as absent from `17OBDG01` (`in_17obdg01 == Some(false)`).
    #[must_use]
    pub fn not_in_17obdg01(&self) -> Vec<&DtcRecord> {
        self.by_code
            .values()
            .filter(|r| r.in_17obdg01 == Some(false))
            .collect()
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
