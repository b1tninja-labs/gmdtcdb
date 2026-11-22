//! The documented app <-> 17OBDG01 cross-reference and the authoritative aggregate counts.
//!
//! The full 841-code name table is embedded from `data/dtc_names.json`. This module holds two
//! things that must be *sourced*, not computed: the aggregate counts, and a one-line gist of the GM
//! monitor for a spot-verified subset of codes.
//!
//! The exact per-code `17OBDG01` membership is no longer limited to a spot-verified subset: it is
//! derived from GM's `17OBDG01 Hybrid Diagnostics` itself and embedded in `data/obdg01_members.json`
//! (every app code whose DTC token appears in that document; see `tools/extract_obdg01_membership.py`
//! and `docs/sources.md`). That derivation reproduces the per-prefix totals below *exactly* — the
//! document carries [`OBDG01_FAULT_CODE_TOTAL`] distinct DTC tokens, [`IN_BOTH_TOTAL`] of them shared
//! with the app table — so the primary source now confirms the `volt` `docs/GM-DTC-REFERENCE.md`
//! figures these constants were first taken from. The `CROSSREF` table below adds the monitor gist
//! for a representative spot-verified subset; the app name is joined from the embedded table, not
//! duplicated here. A test asserts the totals, so the dataset's scale can never silently drift.

/// A per-prefix count: the leading letter and how many codes carry it.
pub type PrefixCount = (char, u32);

/// App DTC-name table per-prefix counts, from `volt` `docs/GM-DTC-REFERENCE.md`.
pub const APP_DTC_COUNTS: [PrefixCount; 4] = [('P', 309), ('B', 139), ('C', 63), ('U', 330)];
/// Total codes in the app DTC-name table.
pub const APP_DTC_TOTAL: u32 = 841;

/// 17OBDG01 distinct-fault-code per-prefix counts. First taken from `volt`
/// `docs/GM-DTC-REFERENCE.md`; now reproduced from GM `17OBDG01 Hybrid Diagnostics` by
/// `tools/extract_obdg01_membership.py` (distinct DTC tokens in the document).
pub const OBDG01_FAULT_CODE_COUNTS: [PrefixCount; 4] =
    [('P', 1442), ('C', 80), ('U', 64), ('B', 3)];
/// Total distinct fault codes documented in 17OBDG01.
pub const OBDG01_FAULT_CODE_TOTAL: u32 = 1589;

/// Per-prefix counts of codes present in BOTH sources — the exact intersection embedded in
/// `data/obdg01_members.json` (B is 0: the app's body/airbag codes are disjoint from the powertrain
/// certification document).
pub const IN_BOTH_COUNTS: [PrefixCount; 4] = [('P', 269), ('U', 49), ('C', 20), ('B', 0)];
/// Total codes documented as present in both sources.
pub const IN_BOTH_TOTAL: u32 = 338;

/// The app DTC-name table per-prefix counts, from the documented source.
#[must_use]
pub const fn app_counts() -> [PrefixCount; 4] {
    APP_DTC_COUNTS
}

/// The 17OBDG01 distinct-fault-code per-prefix counts, from the documented source.
#[must_use]
pub const fn obdg01_counts() -> [PrefixCount; 4] {
    OBDG01_FAULT_CODE_COUNTS
}

/// The per-prefix counts of codes present in both sources, from the documented source.
#[must_use]
pub const fn in_both_counts() -> [PrefixCount; 4] {
    IN_BOTH_COUNTS
}

/// One spot-verified cross-reference row: a display code, whether 17OBDG01 carries it, and a gist
/// of the GM monitor. The app name is not duplicated here; it is joined from the embedded table.
pub type CrossRef = (&'static str, bool, &'static str);

/// The representative, spot-verified subset from `volt` `docs/GM-DTC-REFERENCE.md`.
pub const CROSSREF: &[CrossRef] = &[
    // High-voltage battery & HV system
    (
        "P0A0D",
        true,
        "HVIL interlock voltage out of range for the commanded state",
    ),
    ("P0A7E", true, "hybrid battery pack over-temperature"),
    (
        "P0A7F",
        true,
        "pack power-limit capability below end-of-life threshold",
    ),
    (
        "P0AE3",
        true,
        "precharge contactor stuck open; insufficient HV-bus voltage during precharge",
    ),
    (
        "P0AF8",
        true,
        "pack-voltage vs TPIM/charger bus correlation > 16 V",
    ),
    ("P0AFB", true, "pack or any cell over-voltage"),
    (
        "P0B13",
        true,
        "fine vs coarse current sensor correlation > 10 A",
    ),
    (
        "P0C76",
        true,
        "HV discharge time too long after contactors open",
    ),
    ("P0D5E", true, "charger HV present after a contactor opens"),
    // Drive motor & inverter (TPIM)
    ("P0A1C", true, "motor control processor integrity fault"),
    (
        "P0A79",
        true,
        "IGBT desaturation (phase short) present too long",
    ),
    ("P0AF5", true, "inverter phase-temp sensor circuit high"),
    (
        "P0C04",
        true,
        "phase overcurrent above threshold (dual fail timers)",
    ),
    ("P0C16", true, "inverter phase W over-temperature"),
    (
        "P0C19",
        true,
        "commanded vs actual motor torque difference exceeds threshold",
    ),
    (
        "P0C5C",
        true,
        "motor resolver output below out-of-range-low threshold",
    ),
    // On-board charger & charge cord
    (
        "P0CF6",
        true,
        "J1772 control-pilot normalized voltage out of range high (> 0.55)",
    ),
    (
        "P0D01",
        true,
        "control-pilot/ventilation switch normalized voltage out of band",
    ),
    (
        "P0D26",
        true,
        "charge-bus precharge fails to reach the voltage band in time",
    ),
    (
        "P0D40",
        true,
        "AC input voltage-sensor duty cycle out of range high",
    ),
    ("P0D59", true, "proximity-detect circuit voltage > 4.80 V"),
    // Auxiliary transmission fluid pump
    (
        "P0B07",
        true,
        "phase-W open circuit at the stator current-vector peak",
    ),
    (
        "P0C28",
        true,
        "motor overcurrent above threshold (dual fail timers)",
    ),
    // Engine / range-extender (ECM)
    ("P1101", true, "MAF vs modeled-airflow residual error"),
    (
        "P2097",
        true,
        "post-cat fuel trim out of high-limit authority (too lean)",
    ),
    (
        "P2138",
        true,
        "APP sensor 1-2 correlation difference too high",
    ),
    (
        "P2535",
        true,
        "run/crank line voltage > 6.0 V (relay short-to-power)",
    ),
    // Communication — in the 17OBDG01 powertrain set
    (
        "U0073",
        true,
        "CAN Bus A off: bus-off count exceeds threshold in the sample window",
    ),
    (
        "U0074",
        true,
        "GM text labels this Bus B off (app: Powertrain Expansion CAN)",
    ),
    (
        "U007A",
        true,
        "GM text: Bus H off; controller in bus-off while sending/receiving",
    ),
    (
        "U0100",
        true,
        "ECM stops sending on Bus A within the time limit",
    ),
    ("U0111", true, "BECM loss-of-communication (VICM section)"),
    (
        "U0129",
        true,
        "Brake System Control Module (OBD Module ID 7E5) messages not received",
    ),
    ("U0140", true, "BCM expected messages not received"),
    (
        "U016B",
        true,
        "electric A/C compressor control module comm loss (GM U-code set)",
    ),
    // Communication — NOT in 17OBDG01 (module the app decodes from its GMLAN table)
    (
        "U0121",
        false,
        "not in the 17OBDG01 powertrain set; app module: EBCM",
    ),
    (
        "U0146",
        false,
        "not in the 17OBDG01 powertrain set; app module: Serial Data Gateway Module",
    ),
    (
        "U0151",
        false,
        "not in the 17OBDG01 powertrain set; app module: airbag SDM",
    ),
    (
        "U0155",
        false,
        "not in the 17OBDG01 powertrain set; app module: Instrument Panel Cluster",
    ),
    (
        "U0159",
        false,
        "not in the 17OBDG01 powertrain set; app module: Parking Assist Control Module",
    ),
    (
        "U0164",
        false,
        "not in the 17OBDG01 powertrain set; app module: HVAC Control Module",
    ),
    (
        "U0184",
        false,
        "not in the 17OBDG01 powertrain set; app module: Radio (head unit)",
    ),
    (
        "U0415",
        false,
        "not in the 17OBDG01 powertrain set; 'invalid data' variant, app module: EBCM",
    ),
    // Chassis / brake (BSC section of 17OBDG01)
    (
        "C0075",
        true,
        "extended brake-pedal travel outside the defined range",
    ),
    (
        "C0591",
        true,
        "booster motor phase U-V-W current low (leakage below threshold)",
    ),
    (
        "C10EA",
        true,
        "PCM-indicated requested-torque monitor (BSC1 section)",
    ),
];
