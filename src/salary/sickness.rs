use dinar::{Dinar, Rounding};

use super::law::{LawRef, Validity, in_force};
use crate::{Day, JibayaError};

/// The days that the low rate of a sickness lasts (loi 83-11 art. 14).
const DAYS_AT_HALF: u16 = 15;
const VALIDITY: Validity = Validity::new((1997, 1, 1), (2026, 12, 31));

/// What a sickness is, for the fund that pays it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Sickness {
    /// Half of the pay for fifteen days, all of it after.
    Ordinary,
    /// A long illness or a stay in hospital: all of it from the first day.
    LongOrInHospital,
}

/// What social security pays for some days of sickness (loi 83-11 art. 14 and 15). The employer owes nothing.
///
/// `net_month` is the pay of a month less contributions and tax. `days` are days of the calendar, from the first one of
/// the sickness: the allowance is due for each, worked or not. The law gives it for 300 days in two years, or for three
/// years of a long illness: nothing here counts them, nor looks at the right to it.
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day, [`JibayaError::InvalidInput`] for a pay under 0.
pub fn sick_benefit(
    net_month: Dinar,
    days: u16,
    sickness: Sickness,
    on: Day,
) -> Result<Dinar, JibayaError> {
    VALIDITY.check(on)?;
    if net_month.is_negative() {
        return Err(JibayaError::InvalidInput("net_month"));
    }
    let at_half = match sickness {
        Sickness::Ordinary => days.min(DAYS_AT_HALF),
        Sickness::LongOrInHospital => 0,
    };
    // A day is 1/60 of the month at half, 1/30 in full.
    let sixtieths = i64::from(at_half) + 2 * i64::from(days - at_half);
    net_month
        .multiply_ratio(sixtieths, 60, Rounding::HalfUp)
        .map_err(|_| JibayaError::InvalidInput("net_month"))
}

/// The working days that an insured person has to send the certificate of a sick leave. The day it was written for is not
/// one of them (arrêté of 13 February 1984, art. 1).
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day.
pub fn sick_note_days(on: Day) -> Result<u16, JibayaError> {
    VALIDITY.check(on).map(|()| 2)
}

/// The days in a row of a maternity leave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MaternityLeave {
    /// Days of the calendar. An early birth takes none away.
    pub days: u16,
    /// The days it is in force.
    pub validity: Validity,
    /// Where it is written.
    pub law: LawRef,
}

/// The maternity leave that begins on a day (loi 83-11 art. 29). Social security pays it in full. The days added for a
/// child who is ill or disabled are not here.
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day.
pub fn maternity_leave(on: Day) -> Result<&'static MaternityLeave, JibayaError> {
    in_force(&MATERNITY, |row| &row.validity, on)
}

const fn maternity(days: u16, validity: Validity, written_by: &'static str) -> MaternityLeave {
    MaternityLeave {
        days,
        validity,
        law: LawRef {
            text: "Loi 83-11",
            article: "29",
            written_by,
        },
    }
}

static MATERNITY: [MaternityLeave; 2] = [
    maternity(
        98,
        Validity::new((1997, 1, 1), (2025, 7, 21)),
        "Loi 83-11 art. 29",
    ),
    // From the day it was published.
    maternity(
        150,
        Validity::new((2025, 7, 22), (2026, 12, 31)),
        "Loi 25-08",
    ),
];
