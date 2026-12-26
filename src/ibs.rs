use dinar::{Dinar, Rounding};

use crate::amount::{not_negative, share};
use crate::{JibayaError, rates};

/// What a company does (CIDTA 150-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IbsActivity {
    /// Production of goods.
    Production {
        /// The profit put in production equipment during the year (CIDTA 142 bis), 0 for none. Only a production
        /// has a reduced rate for it.
        reinvested: Dinar,
    },
    /// Building, public works and hydraulics.
    Construction,
    /// Tourism and spas, travel agencies aside.
    Tourism,
    /// Any other activity.
    Other,
}

/// Income of a company that is taxed at source (CIDTA 150-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IbsWithholding {
    /// Claims, deposits and guarantees.
    Interest,
    /// Anonymous or bearer securities.
    AnonymousSecurities,
    /// Management contracts.
    Management,
    /// Services of a foreign company without an establishment in Algeria.
    ForeignServices,
}

/// An instalment of the tax and the last day to pay it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Instalment {
    /// The month, from 1.
    pub month: u8,
    /// The day of the month.
    pub day: u8,
    /// What is due.
    pub amount: Dinar,
}

/// The tax on a profit, at the rate of the activity. The profit that a production puts back has its own rate, "dans
/// la limite du bénéfice imposable déclaré": what is over the profit counts for nothing. [`ibs_due`] has the minimum.
///
/// # Errors
/// [`JibayaError::InvalidInput`] for a profit or a reinvested part under 0, [`JibayaError::UnknownYear`] when the
/// codes of the year were not read.
pub fn ibs(profit: Dinar, activity: IbsActivity, year: i16) -> Result<Dinar, JibayaError> {
    not_negative(profit, "profit")?;
    let ibs = &rates(year)?.ibs;
    let at = |part: Dinar, percent| share(part, percent, "profit");
    match activity {
        IbsActivity::Production { reinvested } => {
            not_negative(reinvested, "reinvested")?;
            let reinvested = reinvested.min(profit);
            let kept = profit
                .subtract(reinvested)
                .map_err(|_| JibayaError::InvalidInput("profit"))?;
            at(reinvested, ibs.reinvested)?
                .add(at(kept, ibs.production)?)
                .map_err(|_| JibayaError::InvalidInput("profit"))
        }
        IbsActivity::Construction => at(profit, ibs.construction),
        IbsActivity::Tourism => at(profit, ibs.tourism),
        IbsActivity::Other => at(profit, ibs.other),
    }
}

/// The tax owed on the result of a year: the one of the profit, 10,000 DA at least, "quel que soit le résultat réalisé"
/// (CIDTA 356-9). A loss is a result under 0 and owes the minimum.
///
/// # Errors
/// Those of [`ibs`], but for a loss.
pub fn ibs_due(result: Dinar, activity: IbsActivity, year: i16) -> Result<Dinar, JibayaError> {
    let tax = ibs(result.max(Dinar::ZERO), activity, year)?;
    Ok(tax.max(rates(year)?.ibs.least))
}

/// The tax withheld at source on income of a company (CIDTA 150-2).
///
/// To the centime, interest too: its article (155) sends to articles 123 and 124, and not to article 126, which rounds the
/// one of [`interest_irg`](crate::interest_irg).
///
/// Not covered: the 10 % of the foreign companies of sea transport, the 15 % on the products of shares of a company
/// without an establishment in Algeria, the 5 % on the profits given out that already paid the IBS or are exempt from it
/// (all in 150-2), and the 20 % on the gains on shares of such a company (149 bis, 150-3).
///
/// # Errors
/// [`JibayaError::InvalidInput`] for an amount under 0, [`JibayaError::UnknownYear`] when the codes of the year were
/// not read.
pub fn ibs_withholding(
    amount: Dinar,
    kind: IbsWithholding,
    year: i16,
) -> Result<Dinar, JibayaError> {
    not_negative(amount, "amount")?;
    let ibs = &rates(year)?.ibs;
    let percent = match kind {
        IbsWithholding::Interest => ibs.interest,
        IbsWithholding::AnonymousSecurities => ibs.anonymous_securities,
        IbsWithholding::Management => ibs.management,
        IbsWithholding::ForeignServices => ibs.foreign_services,
    };
    share(amount, percent, "amount")
}

/// The instalments paid during a year, three in the order of their days, each 30 % of `reference`, "arrondi au dinar inférieur" (CIDTA 356-2 and
/// 356-3).
///
/// The caller chooses the year of that tax. It is the last closed one, but an instalment that falls between the closing
/// and the end of the time to declare, 30 April (CIDTA 151), takes the year before, "dont le délai de déclaration est
/// expiré". So March 2026 is on the tax of 2024, June and November on the one of 2025, and June makes up for March: with
/// 100,000 DA for 2024 and 260,000 for 2025, 30,000 in March, then 78,000 + 48,000 in June.
///
/// # Errors
/// [`JibayaError::InvalidInput`] for a tax under 0, [`JibayaError::UnknownYear`] when the codes of the year were not
/// read.
pub fn ibs_instalments(reference: Dinar, year: i16) -> Result<Vec<Instalment>, JibayaError> {
    not_negative(reference, "reference")?;
    let ibs = &rates(year)?.ibs;
    let amount = reference
        .percentage(ibs.instalment, Rounding::Floor)
        .and_then(|exact| Dinar::from_dinars(exact.centimes() / 100))
        .map_err(|_| JibayaError::InvalidInput("reference"))?;
    Ok(ibs
        .instalments_due
        .iter()
        .map(|&(month, day)| Instalment { month, day, amount })
        .collect())
}
