use dinar::Dinar;
use rust_decimal::Decimal;

use super::law::{LawRef, Validity, da, decimal, in_force};
use crate::{Day, JibayaError};

/// Which monthly scale of the income tax.
///
/// A law may add one: the catch-all arm of a `match` must be an error, never a default amount. Pay worked out for a new
/// case as if it were an old one would go unseen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ScaleId {
    /// 2003 and 2004.
    From2003,
    /// 2005 to 2007: the scale of 2003, and a relief that goes further for disabled workers.
    From2005,
    /// 2008 and 2009. Its relief is given from 1 January 2008: LFC 2008 art. 3, which writes it, has no day
    /// of effect and came out on 27 July 2008.
    From2008,
    /// 2010 to 31 May 2020: the scale of 2008, and a second relief for disabled workers and retirees.
    From2010,
    /// 1 June to 31 December 2020: nothing is due up to 30,000 DA.
    FromJune2020,
    /// 2021.
    From2021,
    /// Since 2022.
    From2022,
}

/// A monthly scale: every figure is for one month.
///
/// A caller reads the scales of the law and never owns one, so that no tax is calculated on another:
///
/// ```compile_fail
/// use jibaya::salary::{ScaleId, irg_scale_by_id};
///
/// let mut scale = *irg_scale_by_id(ScaleId::From2022);
/// scale.brackets = &[];
/// ```
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct IrgScale {
    /// Its name.
    pub id: ScaleId,
    /// The days it is in force.
    pub validity: Validity,
    /// The slices that are taxed, from the lowest.
    pub brackets: &'static [Bracket],
    /// Nothing is due on a base up to here, this amount included.
    pub exempt_up_to: Dinar,
    /// What comes off the tax of the brackets.
    pub abatements: Abatements,
    /// What comes off next. One at most applies to a base.
    pub reliefs: &'static [Relief],
    /// Where it is written.
    pub law: LawRef,
}

/// The rate on the part of the base above an amount, up to the next bracket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Bracket {
    /// The amount.
    pub above: Dinar,
    /// The rate: 23 is 23 %.
    pub percent: Decimal,
}

/// A share of the tax, held between two amounts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Abatement {
    /// The share: 40 is 40 %.
    pub percent: Decimal,
    /// The least that comes off.
    pub least: Dinar,
    /// The most that comes off.
    pub most: Dinar,
}

/// Whether the abatement depends on the family.
///
/// A law may add one: the catch-all arm of a `match` must be an error, never a default amount. Pay worked out for a new
/// case as if it were an old one would go unseen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Abatements {
    /// The same for everybody.
    Same(Abatement),
    /// By family, until the end of 2007.
    ByFamily {
        /// For a person who is not married, children or not.
        single: Abatement,
        /// For a married person.
        married: Abatement,
    },
}

/// A second relief, for some bases and some people.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Relief {
    /// Who has it.
    pub statuses: &'static [IrgStatus],
    /// The first base that has it.
    pub from: Dinar,
    /// The first base that has it no more.
    pub below: Dinar,
    /// What it does to the tax left by the abatement.
    pub rule: ReliefRule,
    /// Where it is written, which is not always the article of the scale.
    pub law: LawRef,
}

/// What a relief does to the tax.
///
/// A law may add one: the catch-all arm of a `match` must be an error, never a default amount. Pay worked out for a new
/// case as if it were an old one would go unseen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReliefRule {
    /// Nothing is due.
    Exempt,
    /// A share comes off, up to a limit.
    Share {
        /// The share: 80 is 80 %.
        percent: Decimal,
        /// The most that comes off.
        most: Dinar,
    },
    /// The tax times the first fraction, less the second one in dinars. The two are never divided apart.
    Linear {
        /// Numerator and denominator.
        times: (i64, i64),
        /// Numerator and denominator.
        less: (i64, i64),
    },
}

/// The situation of the person in the eyes of the tax.
///
/// A law may add one: the catch-all arm of a `match` must be an error, never a default amount. Pay worked out for a new
/// case as if it were an old one would go unseen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IrgStatus {
    /// Everybody else.
    Ordinary,
    /// A worker with a motor or mental disability, blind, or deaf and mute, who proves it.
    DisabledWorker,
    /// A retiree of the general scheme. No relief names one before 2008.
    GeneralSchemeRetiree,
}

/// The reduction of the income tax in the southern wilayas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SouthernReduction {
    /// The share of the tax that comes off, from 0 to 1.
    pub share: Decimal,
    /// Where the income is made and the person lives.
    pub wilayas: &'static [SouthernWilaya],
    /// The sectors that do not have it.
    pub sectors_out: &'static [ExcludedSector],
    /// The days it is in force. Here the text gives the end.
    pub validity: Validity,
    /// Where it is written.
    pub law: LawRef,
}

/// A wilaya of the reduction.
///
/// A law may add one: the catch-all arm of a `match` must be an error, never a default amount. Pay worked out for a new
/// case as if it were an old one would go unseen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SouthernWilaya {
    /// Illizi.
    Illizi,
    /// Tindouf.
    Tindouf,
    /// Adrar.
    Adrar,
    /// Tamanghasset.
    Tamanghasset,
    /// Timimoun, since 2020.
    Timimoun,
    /// Bordj Badji Mokhtar, since 2020.
    BordjBadjiMokhtar,
    /// In Salah, since 2020.
    InSalah,
    /// In Guezzam, since 2020.
    InGuezzam,
    /// Djanet, since 2020.
    Djanet,
}

/// A sector without the reduction.
///
/// A law may add one: the catch-all arm of a `match` must be an error, never a default amount. Pay worked out for a new
/// case as if it were an old one would go unseen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExcludedSector {
    /// Hydrocarbons. Distributing and selling petroleum and gas products keeps the reduction.
    Hydrocarbons,
    /// Mines.
    Mines,
}

/// The scale in force on a day.
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day.
pub fn irg_scale(on: Day) -> Result<&'static IrgScale, JibayaError> {
    in_force(&SCALES, |scale| &scale.validity, on)
}

/// A scale by its name, whatever the day.
#[must_use]
pub fn irg_scale_by_id(id: ScaleId) -> &'static IrgScale {
    match id {
        ScaleId::From2003 => &SCALES[0],
        ScaleId::From2005 => &SCALES[1],
        ScaleId::From2008 => &SCALES[2],
        ScaleId::From2010 => &SCALES[3],
        ScaleId::FromJune2020 => &SCALES[4],
        ScaleId::From2021 => &SCALES[5],
        ScaleId::From2022 => &SCALES[6],
    }
}

/// The reduction of the south on a day.
///
/// # Errors
/// [`JibayaError::UnknownDay`] when no text read covers the day.
pub fn southern_reduction(on: Day) -> Result<&'static SouthernReduction, JibayaError> {
    in_force(&SOUTH, |row| &row.validity, on)
}

const fn bracket(above: i64, percent: u32) -> Bracket {
    Bracket {
        above: da(above),
        percent: decimal(percent, 0),
    }
}

const fn abatement(percent: u32, least: i64, most: i64) -> Abatement {
    Abatement {
        percent: decimal(percent, 0),
        least: da(least),
        most: da(most),
    }
}

const fn relief(
    statuses: &'static [IrgStatus],
    from: i64,
    below: i64,
    rule: ReliefRule,
    law: LawRef,
) -> Relief {
    Relief {
        statuses,
        from: da(from),
        below: da(below),
        rule,
        law,
    }
}

/// The exemption of CIDTA 68 d, which LF 2021 art. 8 repealed.
const fn exempt(statuses: &'static [IrgStatus], below: i64, written_by: &'static str) -> Relief {
    let law = cidta("68 d", written_by);
    relief(statuses, 0, below, ReliefRule::Exempt, law)
}

const fn share_2010(from: i64, below: i64, percent: u32) -> Relief {
    let rule = ReliefRule::Share {
        percent: decimal(percent, 0),
        most: da(1_000),
    };
    relief(REDUCED, from, below, rule, LFC_2010)
}

/// LF 2005 changed the relief and left the scale as it was.
const fn scale_2003(id: ScaleId, validity: Validity, reliefs: &'static [Relief]) -> IrgScale {
    IrgScale {
        id,
        validity,
        brackets: BRACKETS_2003,
        exempt_up_to: Dinar::ZERO,
        abatements: Abatements::ByFamily {
            single: abatement(10, 300, 1_500),
            married: abatement(30, 400, 1_500),
        },
        reliefs,
        law: cidta("104", "LF 2003 art. 14"),
    }
}

const fn cidta(article: &'static str, written_by: &'static str) -> LawRef {
    LawRef {
        text: "CIDTA",
        article,
        written_by,
    }
}

const EVERYBODY: &[IrgStatus] = &[IrgStatus::Ordinary];
const DISABLED: &[IrgStatus] = &[IrgStatus::DisabledWorker];
const REDUCED: &[IrgStatus] = &[IrgStatus::DisabledWorker, IrgStatus::GeneralSchemeRetiree];

const BRACKETS_2003: &[Bracket] = &[
    bracket(5_000, 10),
    bracket(15_000, 20),
    bracket(30_000, 30),
    bracket(90_000, 35),
    bracket(270_000, 40),
];
const BRACKETS_2008: &[Bracket] = &[
    bracket(10_000, 20),
    bracket(30_000, 30),
    bracket(120_000, 35),
];
const BRACKETS_2022: &[Bracket] = &[
    bracket(20_000, 23),
    bracket(40_000, 27),
    bracket(80_000, 30),
    bracket(160_000, 33),
    bracket(320_000, 35),
];

const LFC_2010: LawRef = cidta("104", "LFC 2010 art. 2, 3");
const LFC_2020: LawRef = cidta("104", "LFC 2020 art. 9");
const LF_2021: LawRef = cidta("104", "LF 2021 art. 12");
const LF_2022: LawRef = cidta("104 II-3 a", "LF 2022 art. 31");

const FORTY_PERCENT: Abatements = Abatements::Same(abatement(40, 1_000, 1_500));

const EXEMPT_UNDER_20_000: Relief = exempt(REDUCED, 20_000, "LFC 2008 art. 3");
const ORDINARY_2020: ReliefRule = ReliefRule::Linear {
    times: (8, 3),
    less: (20_000, 3),
};
const REDUCED_2020: ReliefRule = ReliefRule::Linear {
    times: (5, 3),
    less: (12_500, 3),
};

static SCALES: [IrgScale; 7] = [
    scale_2003(
        ScaleId::From2003,
        Validity::new((2003, 1, 1), (2004, 12, 31)),
        &[exempt(DISABLED, 12_000, "LF 1998 art. 8")],
    ),
    scale_2003(
        ScaleId::From2005,
        Validity::new((2005, 1, 1), (2007, 12, 31)),
        &[exempt(DISABLED, 15_000, "LF 2005 art. 6")],
    ),
    IrgScale {
        id: ScaleId::From2008,
        validity: Validity::new((2008, 1, 1), (2009, 12, 31)),
        brackets: BRACKETS_2008,
        exempt_up_to: Dinar::ZERO,
        abatements: FORTY_PERCENT,
        reliefs: &[EXEMPT_UNDER_20_000],
        law: cidta("104", "LF 2008 art. 5"),
    },
    IrgScale {
        id: ScaleId::From2010,
        validity: Validity::new((2010, 1, 1), (2020, 5, 31)),
        brackets: BRACKETS_2008,
        exempt_up_to: Dinar::ZERO,
        abatements: FORTY_PERCENT,
        reliefs: &[
            EXEMPT_UNDER_20_000,
            share_2010(20_000, 25_000, 80),
            share_2010(25_000, 30_000, 60),
            share_2010(30_000, 35_000, 30),
            share_2010(35_000, 40_000, 10),
        ],
        law: LFC_2010,
    },
    IrgScale {
        id: ScaleId::FromJune2020,
        validity: Validity::new((2020, 6, 1), (2020, 12, 31)),
        brackets: BRACKETS_2008,
        exempt_up_to: da(30_000),
        abatements: FORTY_PERCENT,
        reliefs: &[
            relief(EVERYBODY, 30_000, 35_000, ORDINARY_2020, LFC_2020),
            relief(REDUCED, 30_000, 40_000, REDUCED_2020, LFC_2020),
        ],
        law: LFC_2020,
    },
    IrgScale {
        id: ScaleId::From2021,
        validity: Validity::new((2021, 1, 1), (2021, 12, 31)),
        brackets: BRACKETS_2008,
        exempt_up_to: da(30_000),
        abatements: FORTY_PERCENT,
        reliefs: &[
            relief(EVERYBODY, 30_000, 35_000, ORDINARY_2020, LF_2021),
            relief(REDUCED, 30_000, 42_500, REDUCED_2020, LF_2021),
        ],
        law: LF_2021,
    },
    IrgScale {
        id: ScaleId::From2022,
        validity: Validity::new((2022, 1, 1), (2026, 12, 31)),
        brackets: BRACKETS_2022,
        exempt_up_to: da(30_000),
        abatements: FORTY_PERCENT,
        reliefs: &[
            relief(
                EVERYBODY,
                30_000,
                35_000,
                ReliefRule::Linear {
                    times: (137, 51),
                    less: (27_925, 8),
                },
                LF_2022,
            ),
            relief(
                REDUCED,
                30_000,
                42_500,
                ReliefRule::Linear {
                    times: (93, 61),
                    less: (81_213, 41),
                },
                LF_2022,
            ),
        ],
        law: LF_2022,
    },
];

const FOUR_WILAYAS: &[SouthernWilaya] = &[
    SouthernWilaya::Illizi,
    SouthernWilaya::Tindouf,
    SouthernWilaya::Adrar,
    SouthernWilaya::Tamanghasset,
];
const NINE_WILAYAS: &[SouthernWilaya] = &[
    SouthernWilaya::Illizi,
    SouthernWilaya::Tindouf,
    SouthernWilaya::Adrar,
    SouthernWilaya::Tamanghasset,
    SouthernWilaya::Timimoun,
    SouthernWilaya::BordjBadjiMokhtar,
    SouthernWilaya::InSalah,
    SouthernWilaya::InGuezzam,
    SouthernWilaya::Djanet,
];
const HYDROCARBONS: &[ExcludedSector] = &[ExcludedSector::Hydrocarbons];

const fn south(
    validity: Validity,
    wilayas: &'static [SouthernWilaya],
    sectors_out: &'static [ExcludedSector],
    written_by: &'static str,
) -> SouthernReduction {
    SouthernReduction {
        share: decimal(5, 1),
        wilayas,
        sectors_out,
        validity,
        law: LawRef {
            text: "LF 2000",
            article: "6",
            written_by,
        },
    }
}

/// Each renewal is a row: the wilayas and the sectors changed with some of them.
static SOUTH: [SouthernReduction; 7] = [
    south(
        Validity::new((2000, 1, 1), (2004, 12, 31)),
        FOUR_WILAYAS,
        HYDROCARBONS,
        "LF 2000 art. 6",
    ),
    south(
        Validity::new((2005, 1, 1), (2009, 12, 31)),
        FOUR_WILAYAS,
        HYDROCARBONS,
        "LF 2005 art. 16",
    ),
    south(
        Validity::new((2010, 1, 1), (2012, 12, 31)),
        FOUR_WILAYAS,
        HYDROCARBONS,
        "LF 2010 art. 15",
    ),
    south(
        Validity::new((2013, 1, 1), (2014, 12, 31)),
        FOUR_WILAYAS,
        &[ExcludedSector::Hydrocarbons, ExcludedSector::Mines],
        "LF 2013 art. 21",
    ),
    south(
        Validity::new((2015, 1, 1), (2019, 12, 31)),
        FOUR_WILAYAS,
        HYDROCARBONS,
        "LF 2015 art. 17",
    ),
    south(
        Validity::new((2020, 1, 1), (2024, 12, 31)),
        NINE_WILAYAS,
        HYDROCARBONS,
        "LFC 2020 art. 32",
    ),
    south(
        Validity::new((2025, 1, 1), (2029, 12, 31)),
        NINE_WILAYAS,
        HYDROCARBONS,
        "LF 2025 art. 124",
    ),
];
