use dinar::{Dinar, Rounding};
use rust_decimal::{Decimal, RoundingStrategy};

use crate::amount::{not_negative, share};
use crate::salary::irg::bracket_tax;
use crate::salary::law::da;
use crate::{JibayaError, rates};

/// What a property is let for (CIDTA 104 II-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RentalUse {
    /// A home.
    Home,
    /// Business premises, without furniture or equipment.
    Business,
    /// Land that is not built.
    Land,
    /// Land that is farmed.
    Farm,
}

/// What pays an interest (CIDTA 104 II-4 b).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InterestKind {
    /// A claim, a deposit or a guarantee: on account of the income tax.
    Claim,
    /// Anonymous or bearer securities.
    AnonymousSecurities,
    /// A savings account of an individual.
    Savings,
}

/// The income tax of a year on the scale (CIDTA 104 I). A couple who files together takes 10 % off its income first
/// (CIDTA 6-3). To the centime: the base and the tax are not cut as article 324-1 says.
///
/// # Errors
/// [`JibayaError::InvalidInput`] for an income under 0, [`JibayaError::UnknownYear`] when the codes of the year were
/// not read.
pub fn annual_irg(taxable: Dinar, joint_filing: bool, year: i16) -> Result<Dinar, JibayaError> {
    not_negative(taxable, "taxable")?;
    let irg = &rates(year)?.irg;
    let base = if joint_filing {
        taxable
            .subtract(share(taxable, irg.joint_filing, "taxable")?)
            .map_err(|_| JibayaError::InvalidInput("taxable"))?
    } else {
        taxable
    };
    let tax = bracket_tax(Decimal::new(base.centimes(), 2), irg.brackets);
    da(1)
        .multiply(tax, Rounding::HalfUp)
        .map_err(|_| JibayaError::InvalidInput("taxable"))
}

/// The tax on the gross rent of a year (CIDTA 104 II-2): by the use up to 1,800,000 DA, 7 % on account of the income tax
/// over it.
///
/// # Errors
/// [`JibayaError::InvalidInput`] for a rent under 0, [`JibayaError::UnknownYear`] when the codes of the year were not
/// read.
pub fn rental_irg(gross_rent: Dinar, usage: RentalUse, year: i16) -> Result<Dinar, JibayaError> {
    not_negative(gross_rent, "gross_rent")?;
    let irg = &rates(year)?.irg;
    let percent = match usage {
        _ if gross_rent > irg.rent_limit => irg.rent_over_limit,
        RentalUse::Home => irg.rent_home,
        RentalUse::Business => irg.rent_business,
        RentalUse::Land => irg.rent_land,
        RentalUse::Farm => irg.rent_farm,
    };
    share(gross_rent, percent, "gross_rent")
}

/// The tax withheld on dividends, which settles the income tax on them (CIDTA 104 II-4 a).
///
/// The 10 % of 2026 are for an individual whose tax home is in Algeria. The others stay at 15 % (CIDTA 104 III, DGI
/// circular 08 of 4 March 2026), which this function does not give.
///
/// # Errors
/// [`JibayaError::InvalidInput`] for an amount under 0, [`JibayaError::UnknownYear`] when the codes of the year were
/// not read.
pub fn dividend_irg(amount: Dinar, year: i16) -> Result<Dinar, JibayaError> {
    not_negative(amount, "amount")?;
    share(amount, rates(year)?.irg.dividend, "amount")
}

/// The tax withheld on interest (CIDTA 104 II-4 b). On a savings account it is 1 % up to 50,000 DA of interest and 10 %
/// on the rest.
///
/// To the nearest 10 DA and 10 DA at least (CIDTA 126), so that a payment under 10 DA is taxed more than it is worth.
/// Without interest nothing is due.
///
/// # Errors
/// [`JibayaError::InvalidInput`] for an amount under 0, [`JibayaError::UnknownYear`] when the codes of the year were
/// not read.
pub fn interest_irg(amount: Dinar, kind: InterestKind, year: i16) -> Result<Dinar, JibayaError> {
    not_negative(amount, "amount")?;
    let irg = &rates(year)?.irg;
    if amount == Dinar::ZERO {
        return Ok(amount);
    }
    let of = |part: Dinar, percent: Decimal| {
        Decimal::new(part.centimes(), 2) * percent / Decimal::ONE_HUNDRED
    };
    let tax = match kind {
        InterestKind::Claim => of(amount, irg.interest),
        InterestKind::AnonymousSecurities => of(amount, irg.anonymous_securities),
        InterestKind::Savings => {
            let low = amount.min(irg.savings_limit);
            let high = amount
                .subtract(low)
                .map_err(|_| JibayaError::InvalidInput("amount"))?;
            of(low, irg.savings_low) + of(high, irg.savings_high)
        }
    };
    to_ten_dinars(tax)
}

/// CIDTA 126: "arrondi à la dizaine de dinars la plus voisine, les fractions inférieures à 5 DA étant négligées", and "le
/// minimum de perception est fixé à 10 DA".
fn to_ten_dinars(tax: Decimal) -> Result<Dinar, JibayaError> {
    let tens = (tax / Decimal::TEN)
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
        .max(Decimal::ONE);
    i64::try_from(tens * Decimal::TEN)
        .ok()
        .and_then(|dinars| Dinar::from_dinars(dinars).ok())
        .ok_or(JibayaError::InvalidInput("amount"))
}

/// The tax on the gain of a sale of real estate, halved for the only property of the seller when it is the main home
/// (CIDTA 104 II-5). The yearly abatement of article 79 is not taken off: give the gain after it.
///
/// # Errors
/// [`JibayaError::InvalidInput`] for a gain under 0, [`JibayaError::UnknownYear`] when the codes of the year were not
/// read.
pub fn real_estate_gain_irg(gain: Dinar, main_home: bool, year: i16) -> Result<Dinar, JibayaError> {
    not_negative(gain, "gain")?;
    let irg = &rates(year)?.irg;
    let tax = share(gain, irg.real_estate_gain, "gain")?;
    if !main_home {
        return Ok(tax);
    }
    tax.subtract(share(tax, irg.main_home_reduction, "gain")?)
        .map_err(|_| JibayaError::InvalidInput("gain"))
}

/// The tax on the gain of a sale of shares, lower when the seller puts the gain back (CIDTA 104 II-5). An individual
/// whose tax home is abroad pays 20 % (CIDTA 104 III), which this function does not give.
///
/// # Errors
/// [`JibayaError::InvalidInput`] for a gain under 0, [`JibayaError::UnknownYear`] when the codes of the year were not
/// read.
pub fn securities_gain_irg(gain: Dinar, reinvested: bool, year: i16) -> Result<Dinar, JibayaError> {
    not_negative(gain, "gain")?;
    let irg = &rates(year)?.irg;
    let percent = if reinvested {
        irg.securities_gain_reinvested
    } else {
        irg.securities_gain
    };
    share(gain, percent, "gain")
}
