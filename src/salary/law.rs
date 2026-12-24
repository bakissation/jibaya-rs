use dinar::Dinar;
use rust_decimal::Decimal;

use crate::{Day, JibayaError};

/// Where a figure is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct LawRef {
    /// The code, law or decree: "CIDTA".
    pub text: &'static str,
    /// Its article, in the numbering of the time: "104 II-3 a" since 2022, "104" before.
    pub article: &'static str,
    /// The text that gave the article its present words: "LF 2022 art. 31".
    pub written_by: &'static str,
}

/// The days a row is in force, both included.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Validity {
    /// The first day.
    pub from: Day,
    /// The last day, or the last one covered by a text that was read.
    pub to: Day,
}

impl Validity {
    pub(crate) const fn new(from: (i16, u8, u8), to: (i16, u8, u8)) -> Self {
        Self {
            from: day(from),
            to: day(to),
        }
    }

    pub(crate) fn check(&self, on: Day) -> Result<(), JibayaError> {
        if self.from <= on && on <= self.to {
            Ok(())
        } else {
            Err(JibayaError::UnknownDay(on))
        }
    }
}

/// The row in force on a day.
pub(crate) fn in_force<T>(
    rows: &'static [T],
    validity: impl Fn(&T) -> &Validity,
    on: Day,
) -> Result<&'static T, JibayaError> {
    rows.iter()
        .find(|row| validity(row).check(on).is_ok())
        .ok_or(JibayaError::UnknownDay(on))
}

const fn day((year, month, day): (i16, u8, u8)) -> Day {
    match Day::new(year, month, day) {
        Some(day) => day,
        None => panic!("not a day"),
    }
}

/// Whole dinars, for the figures of a table.
pub(crate) const fn da(dinars: i64) -> Dinar {
    match Dinar::from_dinars(dinars) {
        Ok(amount) => amount,
        Err(_) => panic!("too large"),
    }
}

/// `decimal(1221, 2)` is 12.21, for the figures of a table.
pub(crate) const fn decimal(digits: u32, decimals: u32) -> Decimal {
    Decimal::from_parts(digits, 0, 0, false, decimals)
}
