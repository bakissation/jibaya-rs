#![doc = include_str!("../README.md")]

mod amount;
mod casnos;
mod day;
mod error;
mod ibs;
mod ifu;
mod irg;
mod penalties;
mod rates;
pub mod salary;
mod stamp;
mod vat;

pub use casnos::casnos;
pub use day::Day;
/// The money type of the amounts here.
pub use dinar;
pub use error::JibayaError;
pub use ibs::{
    IbsActivity, IbsWithholding, Instalment, ibs, ibs_due, ibs_instalments, ibs_withholding,
};
pub use ifu::{IfuActivity, ifu, ifu_due};
pub use irg::{
    InterestKind, RentalUse, annual_irg, dividend_irg, interest_irg, real_estate_gain_irg,
    rental_irg, securities_gain_irg,
};
pub use penalties::{insufficiency_penalty, late_payment_penalty, late_return_and_payment_penalty};
pub use rates::{
    CasnosRates, IbsRates, IfuRates, InsufficiencyBand, IrgRates, PenaltyRates, RateSet, StampBand,
    StampRates, VatRates, rates,
};
/// The decimals of the rates and of the bases here.
pub use rust_decimal;
pub use stamp::stamp_duty;
pub use vat::{Cash, may_deduct_vat, prorata, vat};
