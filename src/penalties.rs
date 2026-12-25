use dinar::Dinar;
use rust_decimal::Decimal;

use crate::amount::{not_negative, share};
use crate::{JibayaError, rates};

/// The penalty on a tax paid late (CIDTA 402-2, CTCA 140): 10 %, then 3 % for each month "ou fraction de mois", 25 % at
/// most.
///
/// `months` are those begun since the 3 % runs, 0 before that day: the first of the month after the due date (CIDTA
/// 402-2) or, for the VAT, once the first of the second month is over (CTCA 140). So a VAT due on 20 January and paid on
/// 1 March owes 10 %, and 13 % from 2 March. For a tax by roll the 3 % runs after 30 days, and for the single tax on
/// turnover after a month (CIDTA 402-1).
///
/// # Errors
/// [`JibayaError::InvalidInput`] for a tax under 0, [`JibayaError::UnknownYear`] when the codes of the year were not
/// read.
pub fn late_payment_penalty(tax: Dinar, months: u32, year: i16) -> Result<Dinar, JibayaError> {
    not_negative(tax, "tax")?;
    let rates = &rates(year)?.penalties;
    let percent = rates.late_payment + rates.late_month * Decimal::from(months);
    share(tax, percent.min(rates.late_most), "tax")
}

/// The penalty on a tax both declared and paid late: 15 % for the two, when both are done "au plus tard le dernier jour
/// du mois de l'exigibilité" (CIDTA 402-2, CTCA 140).
///
/// # Errors
/// [`JibayaError::InvalidInput`] for a tax under 0, [`JibayaError::UnknownYear`] when the codes of the year were not
/// read.
pub fn late_return_and_payment_penalty(tax: Dinar, year: i16) -> Result<Dinar, JibayaError> {
    not_negative(tax, "tax")?;
    let percent = rates(year)?.penalties.late_return_and_payment;
    share(tax, percent, "tax")
}

/// The penalty on a tax evaded by a declaration that is too low, without fraud: 10, 15 or 25 % of the whole, by its
/// amount (CIDTA 193-1, CTCA 116-I).
///
/// # Errors
/// [`JibayaError::InvalidInput`] for a tax under 0, [`JibayaError::UnknownYear`] when the codes of the year were not
/// read.
pub fn insufficiency_penalty(evaded: Dinar, year: i16) -> Result<Dinar, JibayaError> {
    not_negative(evaded, "evaded")?;
    let bands = &rates(year)?.penalties.insufficiency;
    let band = bands.iter().rfind(|band| evaded > band.above);
    band.map_or(Ok(Dinar::ZERO), |band| {
        share(evaded, band.percent, "evaded")
    })
}
