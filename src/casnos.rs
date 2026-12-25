use dinar::Dinar;

use crate::amount::{not_negative, share};
use crate::{JibayaError, rates};

/// The social contribution of the self-employed due on 1 January of a year: 15 % of the income of a year, held between
/// one and twenty times the reference wage (décret exécutif 15-289 art. 14).
///
/// `annual_income` is the professional income declared the year before. Under the single tax on turnover it is 25 % of
/// the turnover of that year for goods and 35 % for services (same article, written by décret exécutif 24-49): give that
/// part, not the turnover.
///
/// The reference wage is 18,000 DA a month, so 32,400 DA are due at least and 648,000 at most. Décret exécutif 26-257 of
/// 15 July 2026 (JO 53 of 23 July 2026) puts the minimum wage in force in its place for what is due after it. For 2026
/// this function gives what was due on 1 January, before that decree.
///
/// The first contribution of a new member, the floors by activity from the third year and the 24,000 DA a year that an
/// auto-entrepreneur may choose to pay instead are other rules, which the crate does not have.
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
