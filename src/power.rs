use core::{fmt, str::FromStr};

const MILLIWATTS_PER_KILOWATT: u64 = 1_000_000;
const MAX_LEN: usize = 32;

/// Active power, exact to the milliwatt.
///
/// The limits of NELEV are 270 kW and 500 kW, inclusive, so a rounded value can change the
/// answer. There is no conversion from a floating-point number.
///
/// ```
/// use zerez::Power;
///
/// let power: Power = "269.9".parse()?; // kilowatts
/// assert_eq!(power, Power::from_watts(269_900));
/// assert!(power < Power::from_kilowatts(270));
/// assert_eq!(power.to_string(), "269.9");
/// # Ok::<(), zerez::PowerError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Power(u64);

impl Power {
    /// No power.
    pub const ZERO: Self = Self(0);

    /// Whole kilowatts.
    #[must_use]
    pub const fn from_kilowatts(kilowatts: u32) -> Self {
        Self(kilowatts as u64 * MILLIWATTS_PER_KILOWATT)
    }

    /// Whole watts.
    #[must_use]
    pub const fn from_watts(watts: u32) -> Self {
        Self(watts as u64 * 1000)
    }

    /// The value in milliwatts.
    #[must_use]
    pub const fn milliwatts(self) -> u64 {
        self.0
    }

    pub(crate) const fn plus(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }

    pub(crate) const fn over(self, limit: Self) -> Self {
        Self(self.0.saturating_sub(limit.0))
    }
}

/// Kilowatts without the unit, with as many decimals as needed.
impl fmt::Display for Power {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0 / MILLIWATTS_PER_KILOWATT)?;
        let mut rest = self.0 % MILLIWATTS_PER_KILOWATT;
        if rest > 0 {
            let mut width = 6;
            while rest % 10 == 0 {
                rest /= 10;
                width -= 1;
            }
            write!(f, ".{rest:0width$}")?;
        }
        Ok(())
    }
}

/// Kilowatts as decimal text, such as `270` or `269.9`.
impl FromStr for Power {
    type Err = PowerError;

    fn from_str(text: &str) -> Result<Self, PowerError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(PowerError::Empty);
        }
        let mut value: u64 = 0;
        // Decimal places still to fill; `None` before the point.
        let mut places: Option<u32> = None;
        let mut digit_before = false;
        for (i, c) in text.chars().enumerate() {
            if i == MAX_LEN {
                return Err(PowerError::TooLarge);
            }
            match (c.to_digit(10), places) {
                (Some(d), None) => value = push(value, d)?,
                (Some(0), Some(0)) => {}
                (Some(_), Some(0)) => return Err(PowerError::TooFine),
                (Some(d), Some(n)) => {
                    value = push(value, d)?;
                    places = Some(n - 1);
                }
                (None, None) if c == '.' && digit_before => places = Some(6),
                _ => return Err(PowerError::Unexpected { position: i + 1, found: c }),
            }
            digit_before = c != '.';
        }
        if !digit_before {
            return Err(PowerError::Incomplete);
        }
        10_u64
            .checked_pow(places.unwrap_or(6))
            .and_then(|scale| value.checked_mul(scale))
            .map(Self)
            .ok_or(PowerError::TooLarge)
    }
}

fn push(value: u64, digit: u32) -> Result<u64, PowerError> {
    value.checked_mul(10).and_then(|v| v.checked_add(u64::from(digit))).ok_or(PowerError::TooLarge)
}

/// Why a text is not a power.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PowerError {
    /// Nothing but whitespace.
    Empty,
    /// The text ends with the decimal point.
    Incomplete,
    /// A character that does not belong here, counted from 1.
    Unexpected {
        /// Its place, counted from 1 without leading whitespace.
        position: usize,
        /// The character.
        found: char,
    },
    /// More than six decimals: finer than a milliwatt. It is not rounded.
    TooFine,
    /// Too many digits.
    TooLarge,
}

impl fmt::Display for PowerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("empty: expected kilowatts, such as 269.9"),
            Self::Incomplete => f.write_str("expected a digit after the decimal point"),
            Self::Unexpected { position, found: ',' } => {
                write!(f, "character {position}: write the decimals after a point, not a comma")
            }
            Self::Unexpected { position, found } => {
                write!(
                    f,
                    "character {position}: expected kilowatts, such as 269.9, found `{}`",
                    found.escape_debug()
                )
            }
            Self::TooFine => f.write_str("finer than a milliwatt: use at most six decimals"),
            Self::TooLarge => f.write_str("too many digits for a power in kilowatts"),
        }
    }
}

impl core::error::Error for PowerError {}
