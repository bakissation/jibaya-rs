use dinar::Dinar;
use rust_decimal::Decimal;

use crate::JibayaError;
use crate::salary::Bracket;
use crate::salary::law::{da, decimal};

/// The figures of a year. Rates are in percent: 19 is 19 %.
///
/// The codes are those of the year: CIDTA for direct taxes, CTCA for the VAT.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RateSet {
    /// The year.
    pub year: i16,
    /// Income tax, salaries aside: they go by the day, in [`salary`](crate::salary).
    pub irg: IrgRates,
    /// Tax on company profits.
    pub ibs: IbsRates,
    /// The single tax on turnover.
    pub ifu: IfuRates,
    /// VAT.
    pub vat: VatRates,
    /// Stamp duty on cash.
    pub stamp: StampRates,
    /// Penalties.
    pub penalties: PenaltyRates,
    /// Social contribution of the self-employed.
    pub casnos: CasnosRates,
}

/// Income tax (IRG) of a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct IrgRates {
    /// The scale of a year, twelve times the one of a month (CIDTA 104 I).
    pub brackets: &'static [Bracket],
    /// Taken off the base when a couple files together (CIDTA 6-3).
    pub joint_filing: Decimal,
    /// The rent of a year up to which the rate goes by the use (CIDTA 104 II-2).
    pub rent_limit: Dinar,
    /// Rent of a home.
    pub rent_home: Decimal,
    /// Rent of business premises.
    pub rent_business: Decimal,
    /// Rent of land that is not built.
    pub rent_land: Decimal,
    /// Rent of land that is farmed.
    pub rent_farm: Decimal,
    /// Rent over the limit, whatever the use: on account.
    pub rent_over_limit: Decimal,
    /// Dividends (CIDTA 104 II-4 a).
    pub dividend: Decimal,
    /// Interest on claims, deposits and guarantees (CIDTA 104 II-4 b).
    pub interest: Decimal,
    /// Income of anonymous or bearer securities.
    pub anonymous_securities: Decimal,
    /// The interest of a savings account up to which the low rate holds.
    pub savings_limit: Dinar,
    /// Interest of a savings account, up to the limit.
    pub savings_low: Decimal,
    /// Interest of a savings account, on the part over the limit.
    pub savings_high: Decimal,
    /// Gain on real estate (CIDTA 104 II-5).
    pub real_estate_gain: Decimal,
    /// Taken off that tax for the only property, when it is the main home.
    pub main_home_reduction: Decimal,
    /// Gain on shares.
    pub securities_gain: Decimal,
    /// Gain on shares that is put back.
    pub securities_gain_reinvested: Decimal,
}

/// Tax on company profits (IBS) of a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct IbsRates {
    /// Production of goods (CIDTA 150-1).
    pub production: Decimal,
    /// Building, public works and hydraulics.
    pub construction: Decimal,
    /// Tourism and spas, travel agencies aside.
    pub tourism: Decimal,
    /// Any other activity.
    pub other: Decimal,
    /// The profit that a production puts back (CIDTA 142 bis).
    pub reinvested: Decimal,
    /// The least owed for a year, whatever the result (CIDTA 356-9).
    pub least: Dinar,
    /// Withheld on claims, deposits and guarantees (CIDTA 150-2).
    pub interest: Decimal,
    /// Withheld on anonymous or bearer securities.
    pub anonymous_securities: Decimal,
    /// Withheld on management contracts.
    pub management: Decimal,
    /// Withheld on the services of foreign companies.
    pub foreign_services: Decimal,
    /// Each instalment, on the tax of the last closed year (CIDTA 356-3).
    pub instalment: Decimal,
    /// The last month and day of each instalment (CIDTA 356-2).
    pub instalments_due: &'static [(u8, u8)],
}

/// The single tax on turnover (IFU) of a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct IfuRates {
    /// Production and sale of goods (CIDTA 282 sexies).
    pub goods: Decimal,
    /// Any other activity.
    pub services: Decimal,
    /// Under the status of auto-entrepreneur.
    pub auto_entrepreneur: Decimal,
    /// The least owed for a year (CIDTA 365 bis).
    pub least: Dinar,
    /// The least owed under the status of auto-entrepreneur.
    pub least_auto_entrepreneur: Dinar,
}

/// VAT of a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct VatRates {
    /// The normal rate (CTCA 21).
    pub normal: Decimal,
    /// The reduced rate (CTCA 23).
    pub reduced: Decimal,
    /// The invoice, tax included, over which cash forbids the deduction (CTCA 30).
    pub cash_limit: Dinar,
}

/// Stamp duty on cash of a year (Code du Timbre 100-I).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct StampRates {
    /// The bands, from the lowest. Up to the first one there is no duty.
    pub bands: &'static [StampBand],
    /// The least that is due when there is a duty.
    pub least: Dinar,
}

/// What a sum over an amount pays, up to the next band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct StampBand {
    /// The amount.
    pub above: Dinar,
    /// The duty for each 100 DA of the whole sum, or part of 100 DA.
    pub per_hundred: Dinar,
}

/// Penalties of a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PenaltyRates {
    /// A payment after its day (CIDTA 402-2, CTCA 140).
    pub late_payment: Decimal,
    /// Added for each month begun.
    pub late_month: Decimal,
    /// The most that both can reach.
    pub late_most: Decimal,
    /// Late return and late payment together, both made within the month.
    pub late_return_and_payment: Decimal,
    /// The rates on a tax evaded, from the lowest (CIDTA 193-1, CTCA 116-I).
    pub insufficiency: &'static [InsufficiencyBand],
}

/// The rate on the whole of a tax evaded that is over an amount, up to the next band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct InsufficiencyBand {
    /// The amount.
    pub above: Dinar,
    /// The rate.
    pub percent: Decimal,
}

/// Social contribution of the self-employed (CASNOS), due on 1 January of the year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CasnosRates {
    /// The rate (décret exécutif 15-289 art. 14).
    pub percent: Decimal,
    /// The least base: a year of the reference wage, 18,000 DA a month (décret exécutif 20-240 art. 2).
    pub least_base: Dinar,
    /// The most, twenty times as much.
    pub most_base: Dinar,
}

/// The figures of a year. No year is guessed, and none stands for its neighbour.
///
/// # Errors
/// [`JibayaError::UnknownYear`] when the codes of the year were not read.
pub fn rates(year: i16) -> Result<&'static RateSet, JibayaError> {
    RATES
        .iter()
        .find(|set| set.year == year)
        .ok_or(JibayaError::UnknownYear(year))
}

// LF 2026 art. 11 brought the tax on dividends from 15 % to 10 %. Nothing else here moved between the two years.
static RATES: [RateSet; 2] = [year(2025, 15), year(2026, 10)];

const fn year(year: i16, dividend: u32) -> RateSet {
    RateSet {
        year,
        irg: IrgRates {
            brackets: BRACKETS,
            joint_filing: decimal(10, 0),
            rent_limit: da(1_800_000),
            rent_home: decimal(7, 0),
            rent_business: decimal(15, 0),
            rent_land: decimal(15, 0),
            rent_farm: decimal(10, 0),
            rent_over_limit: decimal(7, 0),
            dividend: decimal(dividend, 0),
            interest: decimal(10, 0),
            anonymous_securities: decimal(50, 0),
            savings_limit: da(50_000),
            savings_low: decimal(1, 0),
            savings_high: decimal(10, 0),
            real_estate_gain: decimal(15, 0),
            main_home_reduction: decimal(50, 0),
            securities_gain: decimal(15, 0),
            securities_gain_reinvested: decimal(5, 0),
        },
        ibs: IbsRates {
            production: decimal(19, 0),
            construction: decimal(23, 0),
            tourism: decimal(23, 0),
            other: decimal(26, 0),
            reinvested: decimal(10, 0),
            least: da(10_000),
            interest: decimal(10, 0),
            anonymous_securities: decimal(40, 0),
            management: decimal(20, 0),
            foreign_services: decimal(30, 0),
            instalment: decimal(30, 0),
            instalments_due: &[(3, 20), (6, 20), (11, 20)],
        },
        ifu: IfuRates {
            goods: decimal(5, 0),
            services: decimal(12, 0),
            auto_entrepreneur: decimal(5, 1),
            least: da(30_000),
            least_auto_entrepreneur: da(10_000),
        },
        vat: VatRates {
            normal: decimal(19, 0),
            reduced: decimal(9, 0),
            cash_limit: da(1_000_000),
        },
        stamp: StampRates {
            bands: STAMP_BANDS,
            least: da(5),
        },
        penalties: PenaltyRates {
            late_payment: decimal(10, 0),
            late_month: decimal(3, 0),
            late_most: decimal(25, 0),
            late_return_and_payment: decimal(15, 0),
            insufficiency: INSUFFICIENCY,
        },
        casnos: CasnosRates {
            percent: decimal(15, 0),
            least_base: da(216_000),
            most_base: da(4_320_000),
        },
    }
}

const BRACKETS: &[Bracket] = &[
    bracket(240_000, 23),
    bracket(480_000, 27),
    bracket(960_000, 30),
    bracket(1_920_000, 33),
    bracket(3_840_000, 35),
];
const STAMP_BANDS: &[StampBand] = &[
    stamp_band(300, 1_00),
    stamp_band(30_000, 1_50),
    stamp_band(100_000, 2_00),
];
const INSUFFICIENCY: &[InsufficiencyBand] = &[
    insufficiency(0, 10),
    insufficiency(50_000, 15),
    insufficiency(200_000, 25),
];

const fn bracket(above: i64, percent: u32) -> Bracket {
    Bracket {
        above: da(above),
        percent: decimal(percent, 0),
    }
}

/// The duty in centimes.
const fn stamp_band(above: i64, per_hundred: i64) -> StampBand {
    StampBand {
        above: da(above),
        per_hundred: match Dinar::from_centimes(per_hundred) {
            Ok(duty) => duty,
            Err(_) => panic!("too large"),
        },
    }
}

const fn insufficiency(above: i64, percent: u32) -> InsufficiencyBand {
    InsufficiencyBand {
        above: da(above),
        percent: decimal(percent, 0),
    }
}
