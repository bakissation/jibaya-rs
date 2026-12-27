use dinar::Dinar;

use crate::amount::{not_negative, share};
use crate::{JibayaError, rates};

/// What a small business does (CIDTA 282 sexies).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IfuActivity {
    /// Production and sale of goods.
    Goods,
    /// Any other activity.
    Services,
    /// Any activity under the status of auto-entrepreneur.
    AutoEntrepreneur,
}

/// The single tax on a turnover, at the rate of the activity (CIDTA 282 sexies). [`ifu_due`] has the minimum.
///
/// # Errors
/// [`JibayaError::InvalidInput`] for a turnover under 0, [`JibayaError::UnknownYear`] when the codes of the year were
/// not read.
pub fn ifu(turnover: Dinar, activity: IfuActivity, year: i16) -> Result<Dinar, JibayaError> {
    not_negative(turnover, "turnover")?;
    let ifu = &rates(year)?.ifu;
    let percent = match activity {
        IfuActivity::Goods => ifu.goods,
        IfuActivity::Services => ifu.services,
        IfuActivity::AutoEntrepreneur => ifu.auto_entrepreneur,
    };
    share(turnover, percent, "turnover")
}

/// The single tax owed for a year: 30,000 DA at least, 10,000 DA for an auto-entrepreneur, "quel que soit le chiffre
/// d'affaires imposable" (CIDTA 365 bis).
///
/// # Errors
/// Those of [`ifu`].
pub fn ifu_due(turnover: Dinar, activity: IfuActivity, year: i16) -> Result<Dinar, JibayaError> {
    let tax = ifu(turnover, activity, year)?;
    let rates = &rates(year)?.ifu;
    Ok(tax.max(match activity {
        IfuActivity::AutoEntrepreneur => rates.least_auto_entrepreneur,
        IfuActivity::Goods | IfuActivity::Services => rates.least,
    }))
}
