"""The DTC display/on-wire format model."""

from __future__ import annotations

import pytest

from gmdtcdb import model


def test_category_from_leading_letter():
    assert model.category_of("P0A7F") == "powertrain"
    assert model.category_of("C0075") == "chassis"
    assert model.category_of("B0013") == "body"
    assert model.category_of("U0184") == "network"


def test_category_rejects_a_non_code():
    with pytest.raises(ValueError, match="not a DTC"):
        model.category_of("X0000")


def test_is_display_code():
    assert model.is_display_code("p0a7f")
    assert not model.is_display_code("P0A7")
    assert not model.is_display_code("P0A7G")


def test_normalize_upper_cases():
    assert model.normalize("p0a7f") == "P0A7F"


@pytest.mark.parametrize(
    ("code", "raw"),
    [
        ("P0A7F", bytes([0x0A, 0x7F])),
        ("P0100", bytes([0x01, 0x00])),
        ("C0075", bytes([0x40, 0x75])),
        ("B0013", bytes([0x80, 0x13])),
        ("U0184", bytes([0xC1, 0x84])),
    ],
)
def test_encode_matches_the_conventional_packing(code, raw):
    assert model.encode(code) == raw


def test_encode_decode_round_trips_every_code():
    # The first digit after the letter occupies only two bits in the on-wire form, so it
    # ranges 0-3 (P0/P1/P2/P3 etc.); the other three digits are full nibbles. Every code
    # in that space must survive a pack/unpack round-trip unchanged.
    for letter in "PCBU":
        for d1 in "0123":
            for d2 in "059F":
                for rest in ("00", "A7", "FF"):
                    code = f"{letter}{d1}{d2}{rest}"
                    assert model.decode(model.encode(code)) == code


def test_encode_rejects_an_unpackable_first_digit():
    # P4xxx cannot be packed: the first digit's on-wire field is only two bits (0-3).
    with pytest.raises(ValueError, match="not packable"):
        model.encode("P4000")


def test_decode_requires_two_bytes():
    with pytest.raises(ValueError, match="two bytes"):
        model.decode(bytes([0x0A]))


def test_the_dtc_service_ids_are_the_iso_14229_values():
    # ISO 14229-1:2013 §11.3 ReadDTCInformation, §11.2 ClearDiagnosticInformation.
    assert model.READ_DTC_INFORMATION == 0x19
    assert model.CLEAR_DIAGNOSTIC_INFORMATION == 0x14
