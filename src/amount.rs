use dinar::{Dinar, Rounding};
use rust_decimal::Decimal;

use crate::JibayaError;

pub(crate) fn not_negative(amount: Dinar, name: &'static str) -> Result<(), JibayaError> {
    if amount.is_negative() {
        Err(JibayaError::InvalidInput(name))
    } else {
        Ok(())
    }
}

/// A percentage of an amount, to the nearest centime.
pub(crate) fn share(
    amount: Dinar,
    percent: Decimal,
    name: &'static str,
) -> Result<Dinar, JibayaError> {
    amount
        .percentage(percent, Rounding::HalfUp)
        .map_err(|_| JibayaError::InvalidInput(name))
}
