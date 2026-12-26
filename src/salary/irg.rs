use dinar::Dinar;
use rust_decimal::{Decimal, RoundingStrategy};

use super::law::{Validity, decimal};
use super::scales::{Abatements, Bracket, IrgScale, IrgStatus, ReliefRule};
use crate::{Day, JibayaError};

/// The person whose tax is calculated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IrgCase {
    /// The situation of the person.
    pub status: IrgStatus,
    /// Whether the person is married. Only the scales before 2008 ask.
    pub married: bool,
    /// The share of the tax that comes off, from 0 to 1: the one of
    /// [`southern_reduction`](super::southern_reduction) for a person who has it, else 0.
    pub reduction: Decimal,
}

/// The tax of a full month, and the parts it is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MonthlyIrg {
    /// The base cut down to 10 DA, or to 1 DA when it is under 10 DA (CIDTA 324-1).
    pub cut_base: Dinar,
    /// The tax of the brackets.
    pub scale_tax: Decimal,
    /// What the abatement takes off, before it is held to the tax itself.
    pub abatement: Decimal,
    /// The tax after the abatement and the relief.
    pub after_relief: Decimal,
    /// The tax after the reduction of the person.
    pub after_reduction: Decimal,
    /// The tax due: to the nearest 0.10 DA, a half up (CIDTA 324-1). A tax collected is rounded to the dinar
    /// when it is paid (LF 2016 art. 36), which this crate does not do.
    pub tax: Dinar,
}

/// The tax on the pay of a full month, contributions already taken off (CIDTA 104 II-3 a; 104 before 2022).
///
/// For a part of a month, give the base brought to the month and multiply the tax by the same part. An amount is
/// first taken to 15 decimals: the noise of a division, 30,009.999...96 for 30,010, would lower the base by 10 DA.
///
/// # Errors
/// [`JibayaError::InvalidInput`] for a base under 0 or beyond what a [`Dinar`] holds, and for a reduction
/// that is not between 0 and 1.
pub fn monthly_irg(
    month_base: Decimal,
    case: &IrgCase,
    scale: &IrgScale,
) -> Result<MonthlyIrg, JibayaError> {
    if case.reduction < Decimal::ZERO || case.reduction > Decimal::ONE {
        return Err(JibayaError::InvalidInput("reduction"));
    }
    let base = cut(month_base)?;
    let cut_base = dinars(base)?;
    if cut_base <= scale.exempt_up_to {
        return Ok(MonthlyIrg {
            cut_base,
            scale_tax: Decimal::ZERO,
            abatement: Decimal::ZERO,
            after_relief: Decimal::ZERO,
            after_reduction: Decimal::ZERO,
            tax: Dinar::ZERO,
        });
    }

    let scale_tax = bracket_tax(base, scale.brackets);
    let rule = match scale.abatements {
        Abatements::Same(same) => same,
        Abatements::ByFamily { married, .. } if case.married => married,
        Abatements::ByFamily { single, .. } => single,
    };
    let abatement = (scale_tax * rule.percent / Decimal::ONE_HUNDRED)
        .clamp(in_dinars(rule.least), in_dinars(rule.most));
    let after_abatement = (scale_tax - abatement).max(Decimal::ZERO);
    let relief = scale.reliefs.iter().find(|relief| {
        relief.statuses.contains(&case.status) && relief.from <= cut_base && cut_base < relief.below
    });
    let after_relief = match relief.map(|relief| relief.rule) {
        None => after_abatement,
        Some(ReliefRule::Exempt) => Decimal::ZERO,
        Some(ReliefRule::Share { percent, most }) => {
            let share = after_abatement * percent / Decimal::ONE_HUNDRED;
            after_abatement - share.min(in_dinars(most))
        }
        Some(ReliefRule::Linear { times, less }) => {
            // One division: 137/51 has no end, and cutting it first moves the tax.
            let numerator = after_abatement * Decimal::from(times.0) * Decimal::from(less.1)
                - Decimal::from(less.0) * Decimal::from(times.1);
            (numerator / (Decimal::from(times.1) * Decimal::from(less.1))).max(Decimal::ZERO)
        }
    };
    let after_reduction = after_relief * (Decimal::ONE - case.reduction);
    Ok(MonthlyIrg {
        cut_base,
        scale_tax,
        abatement,
        after_relief,
        after_reduction,
        tax: to_ten_centimes(after_reduction)?,
    })
}

/// The tax on pay that is not monthly, contributions already taken off: 10 % of the whole, without
/// exemption, scale or abatement (CIDTA 67-4 and 104 II-3 b).
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day, [`JibayaError::InvalidInput`] for an amount
/// under 0 or beyond what a [`Dinar`] holds.
pub fn non_monthly_irg(taxable: Decimal, on: Day) -> Result<Dinar, JibayaError> {
    // LF 2010 art. 6 is the first text read with this rate and "sans application d'abattement"; then
    // LF 2020 art. 17, LF 2021 art. 12, LF 2022 art. 31.
    const VALIDITY: Validity = Validity::new((2010, 1, 1), (2026, 12, 31));
    VALIDITY.check(on)?;
    flat(taxable, 10)
}

/// Occasional intellectual work (CIDTA 67-5).
///
/// A law may add one: the catch-all arm of a `match` must be an error, never a default amount. Pay worked out for a new
/// case as if it were an old one would go unseen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OccasionalWork {
    /// Teaching, research, supervision or assistance, paid by the hour: 10 %.
    TeachingResearchOrAssistance,
    /// Any other occasional work of an intellectual kind: 15 %.
    OtherIntellectual,
}

/// The tax on occasional intellectual work, which settles the income tax on it (CIDTA 104 II-3 c).
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day, [`JibayaError::InvalidInput`] for an amount
/// under 0 or beyond what a [`Dinar`] holds.
pub fn occasional_irg(gross: Decimal, work: OccasionalWork, on: Day) -> Result<Dinar, JibayaError> {
    // LF 2020 art. 17 is the first text with the two rates; then LF 2021 art. 12, LF 2022 art. 31. From
    // 2010 to 2019 there was one rate of 10 %, final up to a yearly limit: another rule.
    const VALIDITY: Validity = Validity::new((2020, 1, 1), (2026, 12, 31));
    VALIDITY.check(on)?;
    let percent = match work {
        OccasionalWork::TeachingResearchOrAssistance => 10,
        OccasionalWork::OtherIntellectual => 15,
    };
    flat(gross, percent)
}

fn flat(base: Decimal, percent: u32) -> Result<Dinar, JibayaError> {
    let base = cut(base)?;
    dinars(base)?;
    to_ten_centimes(base * decimal(percent, 2))
}

/// CIDTA 324-1: down to the dinar under ten dinars, else down to ten dinars.
fn cut(base: Decimal) -> Result<Decimal, JibayaError> {
    if base < Decimal::ZERO {
        return Err(JibayaError::InvalidInput("base"));
    }
    // A base brought to the month is a quotient: 30,010 may arrive with nines to its last digit.
    let base = base.round_dp_with_strategy(15, RoundingStrategy::MidpointAwayFromZero);
    let unit = if base < Decimal::TEN {
        Decimal::ONE
    } else {
        Decimal::TEN
    };
    Ok((base / unit).trunc() * unit)
}

pub(crate) fn bracket_tax(base: Decimal, brackets: &[Bracket]) -> Decimal {
    let mut tax = Decimal::ZERO;
    for (at, bracket) in brackets.iter().enumerate() {
        let above = in_dinars(bracket.above);
        if base <= above {
            break;
        }
        let up_to = brackets
            .get(at + 1)
            .map_or(base, |next| base.min(in_dinars(next.above)));
        tax += (up_to - above) * bracket.percent / Decimal::ONE_HUNDRED;
    }
    tax
}

fn to_ten_centimes(tax: Decimal) -> Result<Dinar, JibayaError> {
    let tens = tax.round_dp_with_strategy(1, RoundingStrategy::MidpointAwayFromZero);
    i64::try_from(tens * Decimal::ONE_HUNDRED)
        .ok()
        .and_then(|centimes| Dinar::from_centimes(centimes).ok())
        .ok_or(JibayaError::InvalidInput("base"))
}

fn dinars(whole: Decimal) -> Result<Dinar, JibayaError> {
    i64::try_from(whole)
        .ok()
        .and_then(|dinars| Dinar::from_dinars(dinars).ok())
        .ok_or(JibayaError::InvalidInput("base"))
}

fn in_dinars(amount: Dinar) -> Decimal {
    Decimal::new(amount.centimes(), 2)
}
