use dinar::{Dinar, Rounding};
use rust_decimal::Decimal;

use crate::amount::not_negative;
use crate::{JibayaError, rates};

/// The stamp duty on a sum received in cash, tax included (Code du Timbre 100-I): so much for each 100 DA or part of
/// it, 5 DA at least, nothing up to 300 DA.
///
/// The rate is the one of the whole sum, not of each part of it: 30,000 DA pay 300 and 30,000.01 pay 451.50.
///
/// # Errors
/// [`JibayaError::InvalidInput`] for a sum under 0, [`JibayaError::UnknownYear`] when the codes of the year were not
/// read.
pub fn stamp_duty(cash_incl_tax: Dinar, year: i16) -> Result<Dinar, JibayaError> {
    const HUNDRED_DINARS: i64 = 10_000; // in centimes
    not_negative(cash_incl_tax, "cash_incl_tax")?;
    let stamp = &rates(year)?.stamp;
    let Some(band) = stamp.bands.iter().rfind(|band| cash_incl_tax > band.above) else {
        return Ok(Dinar::ZERO);
    };
    let hundreds = (cash_incl_tax.centimes() + HUNDRED_DINARS - 1) / HUNDRED_DINARS;
    let duty = band
        .per_hundred
        .multiply(Decimal::from(hundreds), Rounding::HalfUp)
        .map_err(|_| JibayaError::InvalidInput("cash_incl_tax"))?;
    Ok(duty.max(stamp.least))
}
