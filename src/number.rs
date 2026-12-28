use core::{cmp::Ordering, fmt, str::FromStr};

const CERTIFICATE_LEN: usize = 12;
const UNIT_LEN: usize = 17;

/// The number of a certificate in ZEREZ, such as `ZE-R018-RV36`.
///
/// A parsed number is well formed. Whether it is registered, only the register knows.
///
/// ```
/// use zerez::CertificateNumber;
///
/// let number: CertificateNumber = " ze-r018-rv36 ".parse()?;
/// assert_eq!(number.to_string(), "ZE-R018-RV36");
/// # Ok::<(), zerez::NumberError>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CertificateNumber([u8; 8]);

/// The number of a unit or component in ZEREZ, such as `ZE-R018-RV36-0001`: the number of its
/// certificate and a counter.
///
/// A parsed number is well formed. Whether it is registered, only the register knows.
///
/// ```
/// use zerez::UnitNumber;
///
/// let unit: UnitNumber = "ze-r018-rv36-0001".parse()?;
/// assert_eq!(unit.to_string(), "ZE-R018-RV36-0001");
/// assert_eq!(unit.certificate().to_string(), "ZE-R018-RV36");
/// assert_eq!(unit.counter(), 1);
/// # Ok::<(), zerez::NumberError>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnitNumber {
    certificate: CertificateNumber,
    counter: u16,
}

impl UnitNumber {
    /// The certificate this unit belongs to.
    #[must_use]
    pub const fn certificate(self) -> CertificateNumber {
        self.certificate
    }

    /// The last group: the unit's place in the certificate.
    #[must_use]
    pub const fn counter(self) -> u16 {
        self.counter
    }
}

/// Either number, for input that may be one or the other. Sorts by the printed form.
///
/// ```
/// use zerez::Number;
///
/// match "ZE-R018-RV36-0001".parse()? {
///     Number::Unit(unit) => assert_eq!(unit.counter(), 1),
///     Number::Certificate(certificate) => println!("{certificate}"),
/// }
/// # Ok::<(), zerez::NumberError>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Number {
    /// `ZE-XXXX-XXXX`
    Certificate(CertificateNumber),
    /// `ZE-XXXX-XXXX-NNNN`
    Unit(UnitNumber),
}

impl Number {
    /// The certificate: itself, or the one the unit belongs to.
    #[must_use]
    pub const fn certificate(self) -> CertificateNumber {
        match self {
            Self::Certificate(certificate) => certificate,
            Self::Unit(unit) => unit.certificate,
        }
    }

    const fn counter(self) -> Option<u16> {
        match self {
            Self::Certificate(_) => None,
            Self::Unit(unit) => Some(unit.counter),
        }
    }
}

impl Ord for Number {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.certificate(), self.counter()).cmp(&(other.certificate(), other.counter()))
    }
}

impl PartialOrd for Number {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl From<CertificateNumber> for Number {
    fn from(number: CertificateNumber) -> Self {
        Self::Certificate(number)
    }
}

impl From<UnitNumber> for Number {
    fn from(number: UnitNumber) -> Self {
        Self::Unit(number)
    }
}

impl fmt::Display for CertificateNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [a, b, c, d, e, g, h, i] = self.0;
        let text = [b'Z', b'E', b'-', a, b, c, d, b'-', e, g, h, i];
        f.pad(core::str::from_utf8(&text).map_err(|_| fmt::Error)?)
    }
}

impl fmt::Display for UnitNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [a, b, c, d, e, g, h, i] = self.certificate.0;
        // The counter has four digits, so every remainder fits a byte.
        let digit = |place: u16| b'0' + (self.counter / place % 10) as u8;
        let (w, x, y, z) = (digit(1000), digit(100), digit(10), digit(1));
        let text = [b'Z', b'E', b'-', a, b, c, d, b'-', e, g, h, i, b'-', w, x, y, z];
        f.pad(core::str::from_utf8(&text).map_err(|_| fmt::Error)?)
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Certificate(number) => number.fmt(f),
            Self::Unit(number) => number.fmt(f),
        }
    }
}

macro_rules! debug_as_display {
    ($($type:ident)+) => {$(
        impl fmt::Debug for $type {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, concat!(stringify!($type), "({})"), self)
            }
        }
    )+};
}
debug_as_display!(CertificateNumber UnitNumber Number);

/// Any letter case and whitespace around the number are accepted, nothing else.
impl FromStr for Number {
    type Err = NumberError;

    fn from_str(text: &str) -> Result<Self, NumberError> {
        let mut groups = [0; 8];
        let mut slots = groups.iter_mut();
        let mut counter = 0;
        let mut length = 0;
        // Ends at the first character that does not fit, so at the latest one past a unit number.
        for found in text.trim().chars() {
            length += 1;
            let expected = Expected::at(length);
            let upper = found.to_ascii_uppercase();
            let fits = match expected {
                Expected::Char(c) => upper == c,
                Expected::LetterOrDigit => upper.is_ascii_alphanumeric(),
                Expected::Digit => upper.is_ascii_digit(),
                Expected::End => false,
            };
            if !fits {
                return Err(NumberError::Unexpected { position: length, expected, found });
            }
            // `upper` is ASCII here.
            if expected == Expected::LetterOrDigit {
                if let Some(slot) = slots.next() {
                    *slot = upper as u8;
                }
            } else if expected == Expected::Digit {
                counter = counter * 10 + (upper as u16 - u16::from(b'0'));
            }
        }
        let certificate = CertificateNumber(groups);
        match length {
            CERTIFICATE_LEN => Ok(Self::Certificate(certificate)),
            UNIT_LEN => Ok(Self::Unit(UnitNumber { certificate, counter })),
            _ => Err(NumberError::TooShort { position: length + 1, expected: Expected::at(length + 1) }),
        }
    }
}

/// Any letter case and whitespace around the number are accepted, nothing else.
impl FromStr for CertificateNumber {
    type Err = NumberError;

    fn from_str(text: &str) -> Result<Self, NumberError> {
        const AFTER: usize = CERTIFICATE_LEN + 1;
        match text.parse() {
            Ok(Number::Certificate(number)) => Ok(number),
            Ok(Number::Unit(_)) => Err(NumberError::IsUnit),
            Err(error) => Err(match (error, text.trim().chars().nth(CERTIFICATE_LEN)) {
                // Neither a certificate nor a whole unit number: a certificate number ends here.
                (
                    NumberError::Unexpected { position: AFTER.., .. }
                    | NumberError::TooShort { position: AFTER.., .. },
                    Some(found),
                ) => NumberError::Unexpected { position: AFTER, expected: Expected::End, found },
                _ => error,
            }),
        }
    }
}

/// Any letter case and whitespace around the number are accepted, nothing else.
impl FromStr for UnitNumber {
    type Err = NumberError;

    fn from_str(text: &str) -> Result<Self, NumberError> {
        match text.parse()? {
            Number::Unit(number) => Ok(number),
            Number::Certificate(_) => Err(NumberError::IsCertificate),
        }
    }
}

/// What a ZEREZ number has at a position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Expected {
    /// This character.
    Char(char),
    /// A letter from A to Z or a digit.
    LetterOrDigit,
    /// A digit.
    Digit,
    /// Nothing more.
    End,
}

impl Expected {
    /// At a position counted from 1.
    const fn at(position: usize) -> Self {
        match position {
            1 => Self::Char('Z'),
            2 => Self::Char('E'),
            3 | 8 | 13 => Self::Char('-'),
            4..=7 | 9..=12 => Self::LetterOrDigit,
            14..=UNIT_LEN => Self::Digit,
            _ => Self::End,
        }
    }
}

impl fmt::Display for Expected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Char('-') => f.write_str("a hyphen `-`"),
            Self::Char(c) => write!(f, "`{c}`"),
            Self::LetterOrDigit => f.write_str("a letter from A to Z or a digit"),
            Self::Digit => f.write_str("a digit"),
            Self::End => f.write_str("the end of the number"),
        }
    }
}

/// Why a text is not a ZEREZ number. Positions count characters from 1, without leading
/// whitespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NumberError {
    /// A character that does not belong here.
    Unexpected {
        /// Its place.
        position: usize,
        /// What belongs here.
        expected: Expected,
        /// What is here.
        found: char,
    },
    /// The text ends too early.
    TooShort {
        /// The place of the first missing character.
        position: usize,
        /// What belongs there.
        expected: Expected,
    },
    /// A well-formed unit number where a certificate number was asked for.
    IsUnit,
    /// A well-formed certificate number where a unit number was asked for.
    IsCertificate,
}

impl fmt::Display for NumberError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unexpected { position, expected, found } => {
                write!(f, "character {position}: expected {expected}, found `{}`", found.escape_debug())
            }
            Self::TooShort { position, expected } => {
                write!(f, "too short: expected {expected} at character {position}")
            }
            Self::IsUnit => f.write_str("this is a unit number: a certificate number has no last group"),
            Self::IsCertificate => {
                f.write_str("this is a certificate number: a unit number ends with four more digits")
            }
        }
    }
}

impl core::error::Error for NumberError {}
