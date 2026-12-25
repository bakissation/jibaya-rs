use dinar::Dinar;

use crate::amount::{not_negative, share};
use crate::{JibayaError, rates};

/// The social contribution of the self-employed due on 1 January of a year: 15 % of the income of a year, held between
/// one and twenty times the reference wage (décret exécutif 15-289 art. 14).
///
/// The first contribution of a new member, the floors by activity from the third year and the option of the
/// auto-entrepreneur are other rules, which the crate does not have.
///
/// # Errors
/// [`JibayaError::InvalidInput`] for an income under 0, [`JibayaError::UnknownYear`] when the texts of the year were
/// not read.
pub fn casnos(annual_income: Dinar, year: i16) -> Result<Dinar, JibayaError> {
    not_negative(annual_income, "annual_income")?;
    let casnos = &rates(year)?.casnos;
    let base = annual_income.clamp(casnos.least_base, casnos.most_base);
    share(base, casnos.percent, "annual_income")
}
