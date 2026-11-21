//! Integration smoke test: the public API loads the full dataset as a downstream user would.

use gmdtcdb::Database;

#[test]
fn the_public_api_loads_the_full_table() {
    let db = Database::load();
    assert_eq!(db.len(), 841);
    assert!(!db.is_empty());
}
