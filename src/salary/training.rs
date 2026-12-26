use dinar::{Dinar, Rounding};

use super::law::{Validity, decimal};
use crate::{Day, JibayaError};

/// CIDTA 196 ter.
const EMPLOYEES_FOR_TRAINING_TAX: u32 = 20;

/// Half a year of an employer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HalfYear {
    /// The gross pay of the half-year, before contributions and tax.
    pub payroll: Dinar,
    /// Spent on training.
    pub training_spent: Dinar,
    /// Spent on apprenticeship and on interns.
    pub apprenticeship_spent: Dinar,
    /// How many people the employer has.
    pub employees: u32,
}

/// The two training taxes. A return is due even when both are 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TrainingTaxes {
    /// The tax for vocational training.
    pub training: Dinar,
    /// The tax for apprenticeship.
    pub apprenticeship: Dinar,
    /// Whether the employer is too small for the first one. Nobody is for the second.
    pub training_exempt: bool,
}

/// The training taxes of a half-year: for each, 1 % of the payroll less what was spent, never under 0
/// (CIDTA 196 bis to 196 quinquiès).
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day, [`JibayaError::InvalidInput`] for an amount
/// under 0.
pub fn training_taxes(half_year: &HalfYear, on: Day) -> Result<TrainingTaxes, JibayaError> {
    const VALIDITY: Validity = Validity::new((2026, 1, 1), (2026, 12, 31));
    VALIDITY.check(on)?;
    for (amount, name) in [
        (half_year.payroll, "payroll"),
        (half_year.training_spent, "training_spent"),
        (half_year.apprenticeship_spent, "apprenticeship_spent"),
    ] {
        if amount.is_negative() {
            return Err(JibayaError::InvalidInput(name));
        }
    }
    let one_percent = half_year
        .payroll
        .percentage(decimal(1, 0), Rounding::HalfUp)
        .map_err(|_| JibayaError::InvalidInput("payroll"))?;
    let due = |spent: Dinar| {
        one_percent
            .subtract(spent)
            .map(|due| due.max(Dinar::ZERO))
            .map_err(|_| JibayaError::InvalidInput("spent"))
    };
    let training_exempt = half_year.employees < EMPLOYEES_FOR_TRAINING_TAX;
    Ok(TrainingTaxes {
        training: if training_exempt {
            Dinar::ZERO
        } else {
            due(half_year.training_spent)?
        },
        apprenticeship: due(half_year.apprenticeship_spent)?,
        training_exempt,
    })
}
