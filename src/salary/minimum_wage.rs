use dinar::Dinar;
use rust_decimal::Decimal;

use super::law::{LawRef, Validity, da, decimal, in_force};
use crate::{Day, JibayaError};

/// The guaranteed minimum wage (SNMG).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MinimumWage {
    /// For a month.
    pub month: Dinar,
    /// For an hour, as the decree prints it: 18,000 / 173.33 is 103.85, the decree says 103.84.
    pub hour: Dinar,
    /// The hours of that month.
    pub month_hours: Decimal,
    /// The days it is in force.
    pub validity: Validity,
    /// Where it is written.
    pub law: LawRef,
}

/// The minimum wage on a day.
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day.
pub fn minimum_wage(on: Day) -> Result<&'static MinimumWage, JibayaError> {
    in_force(&ROWS, |row| &row.validity, on)
}

const fn row(
    month: i64,
    hour_centimes: i64,
    validity: Validity,
    decree: &'static str,
) -> MinimumWage {
    MinimumWage {
        month: da(month),
        hour: match Dinar::from_centimes(hour_centimes) {
            Ok(hour) => hour,
            Err(_) => panic!("too large"),
        },
        month_hours: decimal(17_333, 2),
        validity,
        law: LawRef {
            text: decree,
            article: "1, 3",
            written_by: decree,
        },
    }
}

static ROWS: [MinimumWage; 3] = [
    row(
        18_000,
        10_384,
        Validity::new((2012, 1, 1), (2020, 5, 31)),
        "Décret présidentiel 11-407",
    ),
    // Published in April 2021, in force since June 2020.
    row(
        20_000,
        11_538,
        Validity::new((2020, 6, 1), (2025, 12, 31)),
        "Décret présidentiel 21-137",
    ),
    row(
        24_000,
        13_846,
        Validity::new((2026, 1, 1), (2026, 12, 31)),
        "Décret présidentiel 26-01",
    ),
];
