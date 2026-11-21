"""gmdtcdb: the full GM Diagnostic Trouble Code database for the Chevrolet Volt.

The package joins the 841-code DTC-name table shipped in the third-party Voltage app
(``io.tripovan.voltage`` v2.3.0, extracted from ``classes.dex``) to GM's own
``17OBDG01 Hybrid Diagnostics`` monitor-certification fault-code set, and offers a
query interface by code, by category and by presence in ``17OBDG01``. It carries the
DTC display/on-wire format model and the dataset; it opens no bus and writes nothing
to a vehicle.
"""

from __future__ import annotations

__version__ = "0.0.0"
