//! The full GM Diagnostic Trouble Code database for the Chevrolet Volt.
//!
//! `gmdtcdb` joins the 841-code DTC-name table shipped in the third-party Voltage app
//! (`io.tripovan.voltage` v2.3.0, extracted from `classes.dex`) to GM's own `17OBDG01 Hybrid
//! Diagnostics` monitor-certification fault-code set, and offers a query interface by code, by
//! category, and by presence in `17OBDG01`. It carries the DTC display/on-wire format model and the
//! dataset; it opens no bus and writes nothing to a vehicle.
//!
//! It is the DTC-database layer a live diagnostic tool consults. The sibling `udsdiag` keeps only a
//! small representative DTC subset; `gmdtcdb` is the complete dataset and the join, and does not
//! depend on `udsdiag` (it mirrors the DTC-format model independently).
//!
//! ```
//! use gmdtcdb::Database;
//! let db = Database::load();
//! assert_eq!(db.len(), 841);
//! let record = db.get("P0A7F").unwrap();
//! assert_eq!(record.name, "Hybrid/EV Battery Pack");
//! ```

pub mod cli;
pub mod crossref;
pub mod database;
pub mod model;

pub use database::{Database, DtcRecord};
pub use model::{Category, DtcError};
