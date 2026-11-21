"""The Diagnostic Trouble Code (DTC) display/on-wire format model.

A DTC is read with ReadDTCInformation (``0x19``) and cleared with
ClearDiagnosticInformation (``0x14``) (ISO 14229-1:2013, §11.3 / §11.2). Its display
form is a letter and four hex digits (e.g. ``P0A7F``); its on-wire form is two bytes.
The letter comes from the top two bits of the first byte: ``P`` powertrain, ``C``
chassis, ``B`` body, ``U`` network.

That two-byte packing is the conventional SAE J2012 / ISO 15031-6 format. Neither
document is in ``primarysource`` (see ``docs/iso-map.md``), so :func:`encode` and
:func:`decode` implement the convention and are marked **unverified** against the
normative source. This model is maintained independently of the sibling ``udsdiag``;
``gmdtcdb`` does not depend on it.
"""

from __future__ import annotations

import re

# ISO 14229-1:2013 service identifiers for the DTC services (see docs/iso-map.md).
READ_DTC_INFORMATION = 0x19
CLEAR_DIAGNOSTIC_INFORMATION = 0x14

_LETTER_TO_BITS: dict[str, int] = {"P": 0b00, "C": 0b01, "B": 0b10, "U": 0b11}
_BITS_TO_LETTER: dict[int, str] = {bits: letter for letter, bits in _LETTER_TO_BITS.items()}

CATEGORY: dict[str, str] = {
    "P": "powertrain",
    "C": "chassis",
    "B": "body",
    "U": "network",
}

_DISPLAY = re.compile(r"^([PCBU])([0-9A-F])([0-9A-F])([0-9A-F])([0-9A-F])$")


def is_display_code(code: str) -> bool:
    """Whether ``code`` is a well-formed DTC display code (e.g. ``P0A7F``)."""
    return bool(_DISPLAY.match(code.upper()))


def category_of(code: str) -> str:
    """``powertrain`` / ``chassis`` / ``body`` / ``network``, from the leading letter."""
    letter = code[:1].upper()
    if letter not in CATEGORY:
        raise ValueError(f"not a DTC display code: {code!r}")
    return CATEGORY[letter]


def normalize(code: str) -> str:
    """The canonical upper-case display code, or raise if malformed."""
    upper = code.upper()
    if not _DISPLAY.match(upper):
        raise ValueError(f"not a DTC display code: {code!r}")
    return upper


def encode(code: str) -> bytes:
    """Pack a display code (e.g. ``P0A7F``) into its two on-wire bytes.

    Conventional SAE J2012 / ISO 15031-6 packing (**unverified** against the normative
    source; see the module docstring and ``docs/iso-map.md``).
    """
    match = _DISPLAY.match(code.upper())
    if not match:
        raise ValueError(f"not a DTC display code: {code!r}")
    letter, d1, d2, d3, d4 = match.groups()
    # The first digit occupies only two bits of the first on-wire byte, so it is 0-3.
    # A higher value cannot be packed without corrupting the category bits.
    if int(d1, 16) > 0b11:
        raise ValueError(f"first DTC digit {d1} is not packable (the on-wire field is two bits): {code!r}")
    byte0 = (_LETTER_TO_BITS[letter] << 6) | (int(d1, 16) << 4) | int(d2, 16)
    byte1 = (int(d3, 16) << 4) | int(d4, 16)
    return bytes([byte0, byte1])


def decode(raw: bytes) -> str:
    """Unpack two on-wire bytes into a display code (the inverse of :func:`encode`)."""
    if len(raw) != 2:
        raise ValueError(f"a DTC is two bytes, got {len(raw)}")
    byte0, byte1 = raw[0], raw[1]
    letter = _BITS_TO_LETTER[(byte0 >> 6) & 0b11]
    d1 = (byte0 >> 4) & 0b11
    d2 = byte0 & 0x0F
    return f"{letter}{d1:X}{d2:X}{byte1:02X}"
