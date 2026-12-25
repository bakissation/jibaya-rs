use dinar::Dinar;
use rust_decimal::{Decimal, RoundingStrategy};

use crate::amount::share;
use crate::{JibayaError, rates};

/// The VAT on an amount before tax, for a rate in percent. A credit note is an amount under 0 and gives back the
/// VAT of its invoice to the same centime. The rates of a year are in [`rates()`].
///
/// # Errors
/// [`JibayaError::InvalidInput`] for a rate that is not between 0 and 100: it may be a year.
pub fn vat(base: Dinar, rate: Decimal) -> Result<Dinar, JibayaError> {
    if rate < Decimal::ZERO || rate > Decimal::ONE_HUNDRED {
        return Err(JibayaError::InvalidInput("rate"));
    }
    share(base, rate, "base")
}

/// The part of a VAT paid that may be deducted by who does not tax all its sales. The percentage goes up to the unit
/// first: "arrondi à l'unité immédiatement supérieure" (CTCA 39), so 61.2 deducts 62 % and 61 stays 61 %.
///
/// It is taken to 15 decimals before that: the noise of a division would add a unit to a whole percentage.
///
/// # Errors
/// [`JibayaError::InvalidInput`] for a percentage that is not between 0 and 100.
pub fn prorata(vat: Dinar, percent: Decimal) -> Result<Dinar, JibayaError> {
    let percent = percent.round_dp_with_strategy(15, RoundingStrategy::MidpointAwayFromZero);
    if percent < Decimal::ZERO || percent > Decimal::ONE_HUNDRED {
        return Err(JibayaError::InvalidInput("percent"));
    }
    share(vat, percent.ceil(), "vat")
}

/// Whether an invoice was paid in cash.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Cash {
    /// Paid by other means.
    No,
    /// Paid in cash.
    Yes,
    /// Paid in cash into a bank or postal account.
    Banked,
}

/// Whether the VAT of an invoice may be deducted, by how it was paid: not when it is over 1,000,000 DA, tax included,
/// and paid in cash, unless the cash went into a bank or postal account (CTCA 30).
///
/// Our reading, as the article does not speak of it: a credit note, under 0, is taken by its size, so that the one of an
/// invoice that was refused gives no VAT back. For a credit note on a part of an invoice, ask for the invoice.
///
/// # Errors
/// [`JibayaError::UnknownYear`] when the codes of the year were not read.
pub fn may_deduct_vat(incl_tax: Dinar, cash: Cash, year: i16) -> Result<bool, JibayaError> {
    let limit = rates(year)?.vat.cash_limit;
    Ok(cash != Cash::Yes || incl_tax.abs() <= limit)
}
