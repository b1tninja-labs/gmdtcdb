//! The DTC display/on-wire format model.

use gmdtcdb::model::{self, Category, DtcError};

#[test]
fn category_from_leading_letter() {
    assert_eq!(model::category_of("P0A7F").unwrap(), Category::Powertrain);
    assert_eq!(model::category_of("C0075").unwrap(), Category::Chassis);
    assert_eq!(model::category_of("B0013").unwrap(), Category::Body);
    assert_eq!(model::category_of("U0184").unwrap(), Category::Network);
}

#[test]
fn category_rejects_a_non_code() {
    assert!(matches!(
        model::category_of("X0000"),
        Err(DtcError::NotADisplayCode(_))
    ));
    assert!(matches!(
        model::category_of("P0A7"),
        Err(DtcError::NotADisplayCode(_))
    ));
    assert!(matches!(
        model::category_of("P0A7G"),
        Err(DtcError::NotADisplayCode(_))
    ));
}

#[test]
fn is_display_code_is_case_insensitive() {
    assert!(model::is_display_code("p0a7f"));
    assert!(!model::is_display_code("P0A7"));
}

#[test]
fn normalize_upper_cases() {
    assert_eq!(model::normalize("p0a7f").unwrap(), "P0A7F");
}

#[test]
fn encode_matches_the_conventional_packing() {
    assert_eq!(model::encode("P0A7F").unwrap(), [0x0A, 0x7F]);
    assert_eq!(model::encode("P0100").unwrap(), [0x01, 0x00]);
    assert_eq!(model::encode("C0075").unwrap(), [0x40, 0x75]);
    assert_eq!(model::encode("B0013").unwrap(), [0x80, 0x13]);
    assert_eq!(model::encode("U0184").unwrap(), [0xC1, 0x84]);
}

#[test]
fn encode_decode_round_trips_every_code() {
    // The first digit after the letter occupies only two bits on the wire, so it ranges 0-3; the
    // other three are full nibbles. Every code in that space must survive a pack/unpack round-trip.
    for letter in ['P', 'C', 'B', 'U'] {
        for d1 in ['0', '1', '2', '3'] {
            for d2 in ['0', '5', '9', 'F'] {
                for rest in ["00", "A7", "FF"] {
                    let code = format!("{letter}{d1}{d2}{rest}");
                    let packed = model::encode(&code).unwrap();
                    assert_eq!(model::decode(&packed).unwrap(), code);
                }
            }
        }
    }
}

#[test]
fn encode_rejects_an_unpackable_first_digit() {
    // P4xxx cannot be packed: the first digit's on-wire field is only two bits (0-3).
    assert!(matches!(
        model::encode("P4000"),
        Err(DtcError::FirstDigitNotPackable(_))
    ));
}

#[test]
fn decode_requires_two_bytes() {
    assert!(matches!(
        model::decode(&[0x0A]),
        Err(DtcError::WrongByteCount(1))
    ));
    assert!(matches!(
        model::decode(&[0x0A, 0x7F, 0x00]),
        Err(DtcError::WrongByteCount(3))
    ));
}

#[test]
fn the_dtc_service_ids_are_the_iso_14229_values() {
    // ISO 14229-1:2013 §11.3 ReadDTCInformation, §11.2 ClearDiagnosticInformation.
    assert_eq!(model::READ_DTC_INFORMATION, 0x19);
    assert_eq!(model::CLEAR_DIAGNOSTIC_INFORMATION, 0x14);
}
