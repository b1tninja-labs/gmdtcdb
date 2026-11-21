"""The documented app <-> 17OBDG01 cross-reference and the authoritative aggregate counts.

The full 841-code name table lives in ``data/dtc_names.json`` (extracted from the app's
``classes.dex``). This module adds the part that must be *sourced*, not computed: which
codes GM's ``17OBDG01 Hybrid Diagnostics`` powertrain-certification document actually
carries, and a one-line gist of the GM monitor for each. Both come from the
spot-verified ~50-row table in ``volt`` ``docs/GM-DTC-REFERENCE.md`` (read-only); see
``docs/sources.md``.

For the ~338 codes present in both sources, only this documented subset is confirmed
one by one; the exact membership of the rest is not asserted here (``in_17obdg01`` is
``None`` for a code outside this subset). The per-prefix totals below *are* asserted and
are checked by a test, so the dataset's scale can never silently drift from the source.
"""

from __future__ import annotations

from dataclasses import dataclass

# Authoritative aggregate counts from volt docs/GM-DTC-REFERENCE.md ("Confidence and
# coverage"). Asserted by tests/test_counts.py so they track the documented source.
APP_DTC_COUNTS: dict[str, int] = {"P": 309, "B": 139, "C": 63, "U": 330}
APP_DTC_TOTAL = 841

OBDG01_FAULT_CODE_COUNTS: dict[str, int] = {"P": 1442, "C": 80, "U": 64, "B": 3}
OBDG01_FAULT_CODE_TOTAL = 1589

# Codes documented as present in BOTH sources (the app table and 17OBDG01). B is ~0:
# the app's body/airbag codes are disjoint from the powertrain certification document.
IN_BOTH_COUNTS: dict[str, int] = {"P": 269, "U": 49, "C": 20, "B": 0}
IN_BOTH_TOTAL = 338


def app_counts() -> dict[str, int]:
    """The app DTC-name table per-prefix counts (P/B/C/U), from the documented source."""
    return dict(APP_DTC_COUNTS)


def obdg01_counts() -> dict[str, int]:
    """The 17OBDG01 distinct-fault-code per-prefix counts, from the documented source."""
    return dict(OBDG01_FAULT_CODE_COUNTS)


def in_both_counts() -> dict[str, int]:
    """The per-prefix counts of codes present in both sources, from the documented source."""
    return dict(IN_BOTH_COUNTS)


@dataclass(frozen=True, slots=True)
class CrossRef:
    """One spot-verified cross-reference row: whether 17OBDG01 carries the code, with a gist."""

    code: str
    in_17obdg01: bool
    gm_note: str = ""


# The representative, spot-verified subset from volt docs/GM-DTC-REFERENCE.md. The app
# name is NOT duplicated here; it is joined from data/dtc_names.json by code.
CROSSREF: tuple[CrossRef, ...] = (
    # High-voltage battery & HV system
    CrossRef("P0A0D", True, "HVIL interlock voltage out of range for the commanded state"),
    CrossRef("P0A7E", True, "hybrid battery pack over-temperature"),
    CrossRef("P0A7F", True, "pack power-limit capability below end-of-life threshold"),
    CrossRef("P0AE3", True, "precharge contactor stuck open; insufficient HV-bus voltage during precharge"),
    CrossRef("P0AF8", True, "pack-voltage vs TPIM/charger bus correlation > 16 V"),
    CrossRef("P0AFB", True, "pack or any cell over-voltage"),
    CrossRef("P0B13", True, "fine vs coarse current sensor correlation > 10 A"),
    CrossRef("P0C76", True, "HV discharge time too long after contactors open"),
    CrossRef("P0D5E", True, "charger HV present after a contactor opens"),
    # Drive motor & inverter (TPIM)
    CrossRef("P0A1C", True, "motor control processor integrity fault"),
    CrossRef("P0A79", True, "IGBT desaturation (phase short) present too long"),
    CrossRef("P0AF5", True, "inverter phase-temp sensor circuit high"),
    CrossRef("P0C04", True, "phase overcurrent above threshold (dual fail timers)"),
    CrossRef("P0C16", True, "inverter phase W over-temperature"),
    CrossRef("P0C19", True, "commanded vs actual motor torque difference exceeds threshold"),
    CrossRef("P0C5C", True, "motor resolver output below out-of-range-low threshold"),
    # On-board charger & charge cord
    CrossRef("P0CF6", True, "J1772 control-pilot normalized voltage out of range high (> 0.55)"),
    CrossRef("P0D01", True, "control-pilot/ventilation switch normalized voltage out of band"),
    CrossRef("P0D26", True, "charge-bus precharge fails to reach the voltage band in time"),
    CrossRef("P0D40", True, "AC input voltage-sensor duty cycle out of range high"),
    CrossRef("P0D59", True, "proximity-detect circuit voltage > 4.80 V"),
    # Auxiliary transmission fluid pump
    CrossRef("P0B07", True, "phase-W open circuit at the stator current-vector peak"),
    CrossRef("P0C28", True, "motor overcurrent above threshold (dual fail timers)"),
    # Engine / range-extender (ECM)
    CrossRef("P1101", True, "MAF vs modeled-airflow residual error"),
    CrossRef("P2097", True, "post-cat fuel trim out of high-limit authority (too lean)"),
    CrossRef("P2138", True, "APP sensor 1-2 correlation difference too high"),
    CrossRef("P2535", True, "run/crank line voltage > 6.0 V (relay short-to-power)"),
    # Communication — in the 17OBDG01 powertrain set
    CrossRef("U0073", True, "CAN Bus A off: bus-off count exceeds threshold in the sample window"),
    CrossRef("U0074", True, "GM text labels this Bus B off (app: Powertrain Expansion CAN)"),
    CrossRef("U007A", True, "GM text: Bus H off; controller in bus-off while sending/receiving"),
    CrossRef("U0100", True, "ECM stops sending on Bus A within the time limit"),
    CrossRef("U0111", True, "BECM loss-of-communication (VICM section)"),
    CrossRef("U0129", True, "Brake System Control Module (OBD Module ID 7E5) messages not received"),
    CrossRef("U0140", True, "BCM expected messages not received"),
    CrossRef("U016B", True, "electric A/C compressor control module comm loss (GM U-code set)"),
    # Communication — NOT in 17OBDG01 (module the app decodes from its GMLAN table)
    CrossRef("U0121", False, "not in the 17OBDG01 powertrain set; app module: EBCM"),
    CrossRef("U0146", False, "not in the 17OBDG01 powertrain set; app module: Serial Data Gateway Module"),
    CrossRef("U0151", False, "not in the 17OBDG01 powertrain set; app module: airbag SDM"),
    CrossRef("U0155", False, "not in the 17OBDG01 powertrain set; app module: Instrument Panel Cluster"),
    CrossRef("U0159", False, "not in the 17OBDG01 powertrain set; app module: Parking Assist Control Module"),
    CrossRef("U0164", False, "not in the 17OBDG01 powertrain set; app module: HVAC Control Module"),
    CrossRef("U0184", False, "not in the 17OBDG01 powertrain set; app module: Radio (head unit)"),
    CrossRef("U0415", False, "not in the 17OBDG01 powertrain set; 'invalid data' variant, app module: EBCM"),
    # Chassis / brake (BSC section of 17OBDG01)
    CrossRef("C0075", True, "extended brake-pedal travel outside the defined range"),
    CrossRef("C0591", True, "booster motor phase U-V-W current low (leakage below threshold)"),
    CrossRef("C10EA", True, "PCM-indicated requested-torque monitor (BSC1 section)"),
)

CROSSREF_BY_CODE: dict[str, CrossRef] = {row.code: row for row in CROSSREF}
