use dinar::{Dinar, Rounding};
use rust_decimal::Decimal;

use super::law::{LawRef, Validity, decimal, in_force};
use crate::{Day, JibayaError};

/// A branch of social security.
///
/// A law may add one: the catch-all arm of a `match` must be an error, never a default amount. Pay worked out for a new
/// case as if it were an old one would go unseen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Branch {
    /// Sickness, maternity, disability, death.
    SocialInsurance,
    /// Work accidents and occupational diseases.
    WorkAccidents,
    /// Pension.
    Pension,
    /// Unemployment.
    Unemployment,
    /// Early retirement.
    EarlyRetirement,
}

/// The rates of a branch: 11.5 is 11.5 %.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CnasBranch {
    /// The branch.
    pub branch: Branch,
    /// Paid by the employer.
    pub employer: Decimal,
    /// Withheld from the employee.
    pub employee: Decimal,
    /// Paid by the fund for social works.
    pub social_fund: Decimal,
}

/// The rates of the social contributions on a salary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CnasRates {
    /// The branches, five today.
    pub branches: &'static [CnasBranch],
    /// The share of the fund for social works that goes to the housing fund (FNPOS), outside the branches.
    pub housing_fund: Decimal,
    /// The days they are in force.
    pub validity: Validity,
    /// Where the branches are written. The housing fund is in décret exécutif 94-186 art. 3.
    pub law: LawRef,
}

/// The contributions on a base, each rounded on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CnasShares {
    /// Withheld from the employee.
    pub employee: Dinar,
    /// Paid by the employer.
    pub employer: Dinar,
    /// Paid by the fund for social works to the pension branch.
    pub social_fund: Dinar,
    /// Paid by the fund for social works to the housing fund (FNPOS).
    pub housing_fund: Dinar,
}

/// The contributions of the building trades (CACOBATPH) on a base, each rounded on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BuildingShares {
    /// Paid leave, paid by the employer.
    pub leave: Dinar,
    /// Bad weather, paid by the employer.
    pub bad_weather_employer: Dinar,
    /// Bad weather, withheld from the employee.
    pub bad_weather_employee: Dinar,
}

/// The rates of the social contributions on a day.
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day.
pub fn cnas_rates(on: Day) -> Result<&'static CnasRates, JibayaError> {
    in_force(&CNAS, |row| &row.validity, on)
}

/// The social contributions on a base. There is no ceiling. A base under 0, when pay is taken back, gives
/// the same shares with the other sign.
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day.
pub fn cnas(base: Dinar, on: Day) -> Result<CnasShares, JibayaError> {
    let rates = cnas_rates(on)?;
    let total =
        |rate: fn(&CnasBranch) -> Decimal| share(base, rates.branches.iter().map(rate).sum());
    Ok(CnasShares {
        employee: total(|branch| branch.employee)?,
        employer: total(|branch| branch.employer)?,
        social_fund: total(|branch| branch.social_fund)?,
        housing_fund: share(base, rates.housing_fund)?,
    })
}

/// The contributions of the building trades on a base, which is the one of the social contributions
/// (décret exécutif 97-46 art. 2 and 3).
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day.
pub fn building_shares(base: Dinar, on: Day) -> Result<BuildingShares, JibayaError> {
    const VALIDITY: Validity = Validity::new((1997, 3, 1), (2026, 12, 31));
    const LEAVE: Decimal = decimal(1221, 2);
    const BAD_WEATHER: Decimal = decimal(375, 3);
    VALIDITY.check(on)?;
    Ok(BuildingShares {
        leave: share(base, LEAVE)?,
        bad_weather_employer: share(base, BAD_WEATHER)?,
        bad_weather_employee: share(base, BAD_WEATHER)?,
    })
}

fn share(base: Dinar, percent: Decimal) -> Result<Dinar, JibayaError> {
    base.percentage(percent, Rounding::HalfUp)
        .map_err(|_| JibayaError::InvalidInput("base"))
}

/// Rates in hundredths of a percent.
const fn branch(branch: Branch, employer: u32, employee: u32, social_fund: u32) -> CnasBranch {
    CnasBranch {
        branch,
        employer: decimal(employer, 2),
        employee: decimal(employee, 2),
        social_fund: decimal(social_fund, 2),
    }
}

// The decree gives no day of effect and was published on 16/09/2015: the first whole month after it.
static CNAS: [CnasRates; 1] = [CnasRates {
    branches: &[
        branch(Branch::SocialInsurance, 11_50, 1_50, 0),
        branch(Branch::WorkAccidents, 1_25, 0, 0),
        branch(Branch::Pension, 11_00, 6_75, 50),
        branch(Branch::Unemployment, 1_00, 50, 0),
        branch(Branch::EarlyRetirement, 25, 25, 0),
    ],
    housing_fund: decimal(5, 1),
    validity: Validity::new((2015, 10, 1), (2026, 12, 31)),
    law: LawRef {
        text: "Décret 94-187",
        article: "2",
        written_by: "Décret exécutif 15-236 art. 1",
    },
}];
