//! The Diagnostic Trouble Code (DTC) display/on-wire format model.
//!
//! A DTC is read with `ReadDTCInformation` (`0x19`) and cleared with `ClearDiagnosticInformation`
//! (`0x14`) (ISO 14229-1:2013, §11.3 / §11.2). Its display form is a letter and four hex digits
//! (e.g. `P0A7F`); its on-wire form is two bytes. The letter comes from the top two bits of the
//! first byte: `P` powertrain, `C` chassis, `B` body, `U` network.
//!
//! That two-byte packing is the conventional SAE J2012 / ISO 15031-6 format. Neither document is
//! in `primarysource` (see `docs/iso-map.md`), so [`encode`] and [`decode`] implement the
//! convention and are **unverified** against the normative source. This model is maintained
//! independently of the sibling `udsdiag`.

use std::fmt;

/// ISO 14229-1:2013 §11.3 `ReadDTCInformation` service identifier.
pub const READ_DTC_INFORMATION: u8 = 0x19;
/// ISO 14229-1:2013 §11.2 `ClearDiagnosticInformation` service identifier.
pub const CLEAR_DIAGNOSTIC_INFORMATION: u8 = 0x14;

/// The top-level category a DTC's leading letter denotes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Category {
    /// `P`: powertrain.
    Powertrain,
    /// `C`: chassis.
    Chassis,
    /// `B`: body.
    Body,
    /// `U`: network / communication.
    Network,
}

impl Category {
    /// The lowercase category name (`"powertrain"`, `"chassis"`, `"body"`, `"network"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Category::Powertrain => "powertrain",
            Category::Chassis => "chassis",
            Category::Body => "body",
            Category::Network => "network",
        }
    }

    /// The display-code leading letter for this category (`'P'`, `'C'`, `'B'`, `'U'`).
    #[must_use]
    pub const fn letter(self) -> char {
        match self {
            Category::Powertrain => 'P',
            Category::Chassis => 'C',
            Category::Body => 'B',
            Category::Network => 'U',
        }
    }

    /// The two-bit on-wire value for this category (`P`=0, `C`=1, `B`=2, `U`=3).
    #[must_use]
    pub const fn bits(self) -> u8 {
        match self {
            Category::Powertrain => 0b00,
            Category::Chassis => 0b01,
            Category::Body => 0b10,
            Category::Network => 0b11,
        }
    }

    /// The category for a display-code leading letter, or `None` if it is not one of P/C/B/U.
    #[must_use]
    pub fn from_letter(letter: char) -> Option<Self> {
        match letter.to_ascii_uppercase() {
            'P' => Some(Category::Powertrain),
            'C' => Some(Category::Chassis),
            'B' => Some(Category::Body),
            'U' => Some(Category::Network),
            _ => None,
        }
    }

    /// The category for a two-bit on-wire value (`0..=3`).
    #[must_use]
    pub const fn from_bits(bits: u8) -> Self {
        match bits & 0b11 {
            0b00 => Category::Powertrain,
            0b01 => Category::Chassis,
            0b10 => Category::Body,
            _ => Category::Network,
        }
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// An error from parsing, encoding, or decoding a DTC.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DtcError {
    /// The string is not a well-formed DTC display code (letter + four hex digits).
    NotADisplayCode(String),
    /// The first digit after the letter is above 3 and will not fit the two-bit on-wire field.
    FirstDigitNotPackable(String),
    /// A raw on-wire DTC must be exactly two bytes; this many were given.
    WrongByteCount(usize),
}

impl fmt::Display for DtcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DtcError::NotADisplayCode(code) => write!(f, "not a DTC display code: {code:?}"),
            DtcError::FirstDigitNotPackable(code) => {
                write!(
                    f,
                    "first DTC digit is not packable (the on-wire field is two bits): {code:?}"
                )
            }
            DtcError::WrongByteCount(n) => write!(f, "a DTC is two bytes, got {n}"),
        }
    }
}

impl std::error::Error for DtcError {}

/// Parse a display code into its category and four nibble digits (0..=15 each).
fn parse_display(code: &str) -> Result<(Category, [u8; 4]), DtcError> {
    let upper = code.to_ascii_uppercase();
    let bytes = upper.as_bytes();
    if bytes.len() != 5 {
        return Err(DtcError::NotADisplayCode(code.to_owned()));
    }
    let category = Category::from_letter(upper.as_str().chars().next().unwrap_or('?'))
        .ok_or_else(|| DtcError::NotADisplayCode(code.to_owned()))?;
    let mut digits = [0u8; 4];
    for (slot, &ch) in digits.iter_mut().zip(&bytes[1..]) {
        let value = (ch as char)
            .to_digit(16)
            .ok_or_else(|| DtcError::NotADisplayCode(code.to_owned()))?;
        *slot = u8::try_from(value).expect("a hex digit is 0..=15");
    }
    Ok((category, digits))
}

/// Whether `code` is a well-formed DTC display code (e.g. `P0A7F`), case-insensitively.
#[must_use]
pub fn is_display_code(code: &str) -> bool {
    parse_display(code).is_ok()
}

/// The category of a DTC display code, from its leading letter.
///
/// # Errors
/// Returns [`DtcError::NotADisplayCode`] if `code` is not a well-formed display code.
pub fn category_of(code: &str) -> Result<Category, DtcError> {
    parse_display(code).map(|(category, _)| category)
}

/// The canonical upper-case display code.
///
/// # Errors
/// Returns [`DtcError::NotADisplayCode`] if `code` is not a well-formed display code.
pub fn normalize(code: &str) -> Result<String, DtcError> {
    parse_display(code)?;
    Ok(code.to_ascii_uppercase())
}

/// Pack a display code (e.g. `P0A7F`) into its two on-wire bytes.
///
/// Conventional SAE J2012 / ISO 15031-6 packing (**unverified** against the normative source; see
/// the module docs and `docs/iso-map.md`).
///
/// # Errors
/// Returns [`DtcError::NotADisplayCode`] if `code` is malformed, or
/// [`DtcError::FirstDigitNotPackable`] if the first digit after the letter is above 3 (the on-wire
/// field for it is only two bits).
pub fn encode(code: &str) -> Result<[u8; 2], DtcError> {
    let (category, [d1, d2, d3, d4]) = parse_display(code)?;
    if d1 > 0b11 {
        return Err(DtcError::FirstDigitNotPackable(code.to_owned()));
    }
    let byte0 = (category.bits() << 6) | (d1 << 4) | d2;
    let byte1 = (d3 << 4) | d4;
    Ok([byte0, byte1])
}

/// Unpack two on-wire bytes into a display code (the inverse of [`encode`]).
///
/// # Errors
/// Returns [`DtcError::WrongByteCount`] if `raw` is not exactly two bytes.
pub fn decode(raw: &[u8]) -> Result<String, DtcError> {
    let [byte0, byte1] =
        *<&[u8; 2]>::try_from(raw).map_err(|_| DtcError::WrongByteCount(raw.len()))?;
    let category = Category::from_bits((byte0 >> 6) & 0b11);
    let d1 = (byte0 >> 4) & 0b11;
    let d2 = byte0 & 0x0F;
    Ok(format!(
        "{}{:X}{:X}{:02X}",
        category.letter(),
        d1,
        d2,
        byte1
    ))
}
