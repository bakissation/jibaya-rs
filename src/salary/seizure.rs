use dinar::{Dinar, Rounding};
use rust_decimal::Decimal;

use super::law::{Validity, decimal};
use super::minimum_wage;
use crate::{Day, JibayaError};

/// The rate on the whole of a net pay that is at most so many minimum wages (CPCMA 776).
const CLASSES: [(i64, u32); 6] = [(1, 10), (2, 15), (3, 20), (4, 25), (5, 30), (6, 40)];
/// The rate over the last class.
const ABOVE: u32 = 50;
/// CPCMA 777.
const MAINTENANCE: u32 = 50;

/// What a salary is seized for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Debt {
    /// Any debt but the next one.
    Ordinary,
    /// A maintenance payment. It is served before the others (CPCMA 779).
    Maintenance,
}

/// The part of a net pay that may be seized.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Seizable {
    /// The rate: 15 is 15 %.
    pub percent: Decimal,
    /// The most that all the creditors of the kind take together. It is cut to the centime, so that the rate is never
    /// passed.
    pub limit: Dinar,
}

/// The part of a net pay that may be seized (CPCMA 776 and 777). The rate goes by the class of the pay and holds for the
/// whole of it: a centime over a limit changes it. Family allowances are not part of that net and are not seized.
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day, [`JibayaError::InvalidInput`] for a net under 0.
pub fn seizable(net: Dinar, debt: Debt, on: Day) -> Result<Seizable, JibayaError> {
    const VALIDITY: Validity = Validity::new((2012, 1, 1), (2026, 12, 31));
    VALIDITY.check(on)?;
    if net.is_negative() {
        return Err(JibayaError::InvalidInput("net"));
    }
    let percent = match debt {
        Debt::Maintenance => MAINTENANCE,
        Debt::Ordinary => {
            let wage = minimum_wage(on)?.month.centimes();
            CLASSES
                .iter()
                .find(|(times, _)| net.centimes() <= wage * times)
                .map_or(ABOVE, |(_, percent)| *percent)
        }
    };
    let percent = decimal(percent, 0);
    Ok(Seizable {
        percent,
        limit: net
            .percentage(percent, Rounding::Floor)
            .map_err(|_| JibayaError::InvalidInput("net"))?,
    })
}
