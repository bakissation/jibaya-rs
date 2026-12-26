use std::collections::BTreeMap;

use dinar::{Dinar, Rounding};
use rust_decimal::Decimal;

use super::irg::{IrgCase, MonthlyIrg, monthly_irg};
use super::scales::irg_scale;
use crate::day::days_in;
use crate::{Day, JibayaError};

/// CIDTA 128-3 c: a period under fifteen days counts for nothing, any other for a month.
const LEAST_DAYS: u32 = 15;

/// The tax on arrears, and the two taxes it is the difference of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ArrearsIrg {
    /// The arrears of one month.
    pub per_month: Decimal,
    /// The tax of a month with them.
    pub with: MonthlyIrg,
    /// The tax of a month without them.
    pub without: MonthlyIrg,
    /// The tax on the arrears, under 0 when pay is taken back.
    pub tax: Dinar,
}

/// How many months the arrears are for (CIDTA 128-3 c): the calendar months with at least fifteen days
/// owed. Each period has its first and last day, both owed.
///
/// The text counts a period under fifteen days as null. The answer is still 1 at least, because
/// [`arrears_irg`] divides by it.
///
/// # Errors
/// [`JibayaError::InvalidInput`] without a period, for one that ends before it begins, and for more than
/// 65,535 months.
pub fn arrears_months(owed: &[(Day, Day)]) -> Result<u16, JibayaError> {
    // One bit for each day, so that a day given twice counts once.
    let mut days: BTreeMap<(i16, u8), u32> = BTreeMap::new();
    for &(from, to) in owed {
        if from > to {
            return Err(JibayaError::InvalidInput("owed"));
        }
        let (mut year, mut month) = (from.year(), from.month());
        while (year, month) <= (to.year(), to.month()) {
            let first = if (year, month) == (from.year(), from.month()) {
                from.day()
            } else {
                1
            };
            let last = if (year, month) == (to.year(), to.month()) {
                to.day()
            } else {
                days_in(year, month)
            };
            *days.entry((year, month)).or_default() |=
                (first..=last).fold(0, |bits, day| bits | 1 << day);
            (year, month) = if month == 12 {
                (year + 1, 1)
            } else {
                (year, month + 1)
            };
        }
    }
    if days.is_empty() {
        return Err(JibayaError::InvalidInput("owed"));
    }
    let months = days
        .values()
        .filter(|bits| bits.count_ones() >= LEAST_DAYS)
        .count();
    u16::try_from(months.max(1)).map_err(|_| JibayaError::InvalidInput("owed"))
}

/// The tax on arrears of monthly pay (CIDTA 128-3): divided by the months they are for, added to the pay
/// of reference, and the difference of tax multiplied by the months. The scale and the situation are those
/// of the day of payment, whatever the months.
///
/// `reference` is the base of a full month; `arrears` have their contributions taken off, and are under 0
/// when pay is taken back. A month that falls under 0 counts as 0.
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day of payment, [`JibayaError::InvalidInput`] for
/// no month, a reference under 0, or an amount beyond what a [`Dinar`] holds.
pub fn arrears_irg(
    reference: Decimal,
    arrears: Decimal,
    months: u16,
    case: &IrgCase,
    paid_on: Day,
) -> Result<ArrearsIrg, JibayaError> {
    let scale = irg_scale(paid_on)?;
    if months == 0 {
        return Err(JibayaError::InvalidInput("months"));
    }
    let too_large = JibayaError::InvalidInput("arrears");
    let per_month = arrears / Decimal::from(months);
    let sum = reference.checked_add(per_month).ok_or(too_large)?;
    let without = monthly_irg(reference, case, scale)?;
    let with = monthly_irg(sum.max(Decimal::ZERO), case, scale)?;
    let tax = with
        .tax
        .subtract(without.tax)
        .and_then(|difference| difference.multiply_ratio(i64::from(months), 1, Rounding::HalfUp))
        .map_err(|_| too_large)?;
    Ok(ArrearsIrg {
        per_month,
        with,
        without,
        tax,
    })
}
