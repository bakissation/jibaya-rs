use rust_decimal::Decimal;

use super::law::{LawRef, Validity, decimal, in_force};
use crate::{Day, JibayaError};

/// What the law fixes about the annual leave of a worker, and about the leave for a family event. An employer may give
/// more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LeaveRules {
    /// Days of the calendar for a month of work (art. 41).
    pub month: Decimal,
    /// The days that a year of work gives (art. 41).
    pub year: Decimal,
    /// The working days that count for a month of work (art. 43).
    pub working_days_of_a_month: u16,
    /// Or the weeks of work.
    pub weeks_of_a_month: u16,
    /// Or the hours, for who works a season or part of the time.
    pub hours_of_a_month: u16,
    /// Over so many working days, the month of hire counts for a whole one (art. 44).
    pub first_month_over: u16,
    /// The most that one long sickness gives, in days of leave: a month of it (art. 47).
    pub long_sickness: Decimal,
    /// The working days, paid, of a family event (art. 54).
    pub family_event_days: u16,
    /// The days they are in force.
    pub validity: Validity,
    /// Where they are written.
    pub law: LawRef,
}

/// The rules on leave on a day.
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day.
pub fn leave_rules(on: Day) -> Result<&'static LeaveRules, JibayaError> {
    in_force(&ROWS, |row| &row.validity, on)
}

static ROWS: [LeaveRules; 1] = [LeaveRules {
    month: decimal(25, 1),
    year: decimal(30, 0),
    working_days_of_a_month: 24,
    weeks_of_a_month: 4,
    hours_of_a_month: 180,
    first_month_over: 15,
    long_sickness: decimal(30, 0),
    family_event_days: 3,
    validity: Validity::new((1997, 1, 1), (2026, 12, 31)),
    law: LawRef {
        text: "Loi 90-11",
        article: "41, 43, 44, 47, 54",
        written_by: "Loi 90-11",
    },
}];
