//! What holds for every base and every day.

use dinar::Dinar;
use jibaya::salary::{
    ArrearsIrg, IrgCase, IrgStatus, ScaleId, Validity, arrears_irg, cnas_rates, irg_scale,
    irg_scale_by_id, leave_rules, maternity_leave, minimum_wage, monthly_irg, southern_reduction,
};
use jibaya::{Day, JibayaError, annual_irg, ibs_instalments, prorata, rates, stamp_duty, vat};
use proptest::prelude::*;
use rust_decimal::Decimal;

type RowOn = fn(Day) -> Result<&'static Validity, JibayaError>;

const SCALES: [ScaleId; 7] = [
    ScaleId::From2003,
    ScaleId::From2005,
    ScaleId::From2008,
    ScaleId::From2010,
    ScaleId::FromJune2020,
    ScaleId::From2021,
    ScaleId::From2022,
];
const STATUSES: [IrgStatus; 3] = [
    IrgStatus::Ordinary,
    IrgStatus::DisabledWorker,
    IrgStatus::GeneralSchemeRetiree,
];

#[test]
fn tax_never_falls() {
    let mut bases = 0;
    for id in SCALES {
        let scale = irg_scale_by_id(id);
        for status in STATUSES {
            for married in [false, true] {
                for reduction in [Decimal::ZERO, Decimal::new(5, 1)] {
                    let case = IrgCase {
                        status,
                        married,
                        reduction,
                    };
                    let mut last = Dinar::ZERO;
                    for base in (0..=200_000).step_by(10) {
                        let tax = monthly_irg(Decimal::from(base), &case, scale).unwrap().tax;
                        assert!(tax >= last, "{id:?} {case:?}: the tax falls at {base}");
                        assert!(
                            tax <= Dinar::from_dinars(base).unwrap(),
                            "{id:?} {case:?}: more than the base at {base}"
                        );
                        last = tax;
                        bases += 1;
                    }
                }
            }
        }
    }
    println!("{bases} bases");
}

#[test]
fn validity_has_no_hole() {
    let day = |year, month, day| Day::new(year, month, day).unwrap();
    // The first day of each table, its last one, and how many rows lie between them.
    let tables: [(&str, RowOn, Day, Day, usize); 6] = [
        (
            "leave",
            |on| leave_rules(on).map(|row| &row.validity),
            day(1997, 1, 1),
            day(2026, 12, 31),
            1,
        ),
        (
            "maternity",
            |on| maternity_leave(on).map(|row| &row.validity),
            day(1997, 1, 1),
            day(2026, 12, 31),
            2,
        ),
        (
            "scales",
            |on| irg_scale(on).map(|row| &row.validity),
            day(2003, 1, 1),
            day(2026, 12, 31),
            7,
        ),
        (
            "south",
            |on| southern_reduction(on).map(|row| &row.validity),
            day(2000, 1, 1),
            day(2029, 12, 31),
            7,
        ),
        (
            "contributions",
            |on| cnas_rates(on).map(|row| &row.validity),
            day(2015, 10, 1),
            day(2026, 12, 31),
            1,
        ),
        (
            "minimum wage",
            |on| minimum_wage(on).map(|row| &row.validity),
            day(2012, 1, 1),
            day(2026, 12, 31),
            3,
        ),
    ];
    for (name, row_on, first, last, count) in tables {
        let mut rows: Vec<&Validity> = Vec::new();
        for year in 1995..=2035 {
            for (month, of_month) in (1..=12).flat_map(|m| (1..=31).map(move |d| (m, d))) {
                let Some(on) = Day::new(year, month, of_month) else {
                    continue;
                };
                let found = row_on(on);
                if on < first || on > last {
                    assert_eq!(found.err(), Some(JibayaError::UnknownDay(on)), "{name}");
                    continue;
                }
                let row = found.unwrap_or_else(|_| panic!("{name}: a hole on {on}"));
                assert!(
                    row.from <= on && on <= row.to,
                    "{name}: a wrong row on {on}"
                );
                // A row that begins before its first day, or after it, shares days or leaves a hole.
                if rows.last() != Some(&row) {
                    assert_eq!(row.from, on, "{name}");
                    rows.push(row);
                }
            }
        }
        assert_eq!(rows.len(), count, "{name}");
        assert_eq!(rows.last().map(|row| row.to), Some(last), "{name}");
    }
}

#[test]
fn a_year_is_read_or_refused() {
    for year in [i16::MIN, -2026, 0, 2024, 2027, i16::MAX] {
        assert_eq!(rates(year).err(), Some(JibayaError::UnknownYear(year)));
    }
}

#[test]
fn the_scale_of_a_year_is_twelve_times_the_one_of_a_month() {
    for year in [2025, 2026] {
        let month = irg_scale(Day::new(year, 6, 30).unwrap()).unwrap().brackets;
        let brackets = rates(year).unwrap().irg.brackets;
        assert_eq!(brackets.len(), month.len());
        for (bracket, of_month) in brackets.iter().zip(month) {
            assert_eq!(
                bracket.above.centimes(),
                12 * of_month.above.centimes(),
                "{year}"
            );
            assert_eq!(bracket.percent, of_month.percent, "{year}");
        }
    }
}

#[test]
fn a_prorata_forgives_the_noise_of_a_division() {
    let paid = Dinar::from_dinars(100).unwrap();
    for whole in [61, 100] {
        for noise in [Decimal::new(1, 20), Decimal::new(-1, 20)] {
            let deducted = prorata(paid, Decimal::from(whole) + noise);
            assert_eq!(deducted, Ok(Dinar::from_dinars(whole).unwrap()), "{whole}");
        }
    }
}

#[test]
fn a_day_is_one_of_the_calendar() {
    for (year, month, day) in [
        (2026, 2, 29),
        (2026, 2, 31),
        (1900, 2, 29),
        (2026, 4, 31),
        (2026, 0, 1),
        (2026, 13, 1),
        (2026, 1, 0),
        (2026, 1, 32),
        (0, 1, 1),
        (10_000, 1, 1),
    ] {
        assert_eq!(Day::new(year, month, day), None, "{year}-{month}-{day}");
    }
    let leap = Day::new(2024, 2, 29).unwrap();
    assert_eq!((leap.year(), leap.month(), leap.day()), (2024, 2, 29));
    assert!(Day::new(2000, 2, 29).is_some());
    assert_eq!(leap.to_string(), "2024-02-29");
    assert!(leap < Day::new(2024, 3, 1).unwrap() && leap > Day::new(2023, 12, 31).unwrap());
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// An invoice and its credit note leave no VAT.
    #[test]
    fn a_credit_note_cancels_its_invoice(base in 0_i64..=1_000_000_000_000, rate in 0_u32..=30, percent in 0_u32..=1000) {
        let (invoice, rate) = (Dinar::from_centimes(base).unwrap(), Decimal::from(rate));
        let paid = vat(invoice, rate).unwrap();
        let back = vat(invoice.negate(), rate).unwrap();
        prop_assert_eq!(paid, back.negate());
        let percent = Decimal::new(percent.into(), 1);
        prop_assert_eq!(prorata(paid, percent).unwrap(), prorata(back, percent).unwrap().negate());
    }

    /// The bands of the stamp duty jump up, never down, and the brackets of the tax neither.
    #[test]
    fn more_never_pays_less(amount in 0_i64..=100_000_000_000, more in 0_i64..=100_000_000) {
        let low = Dinar::from_centimes(amount).unwrap();
        let high = Dinar::from_centimes(amount + more).unwrap();
        prop_assert!(stamp_duty(low, 2026).unwrap() <= stamp_duty(high, 2026).unwrap());
        prop_assert!(annual_irg(low, false, 2026).unwrap() <= annual_irg(high, false, 2026).unwrap());
    }

    /// The instalments are whole dinars and never ask for more than nine tenths of the tax.
    #[test]
    fn instalments_stay_under_the_tax(reference in 0_i64..=1_000_000_000_000) {
        let due = ibs_instalments(Dinar::from_centimes(reference).unwrap(), 2026).unwrap();
        for instalment in due {
            let exact = i128::from(reference) * 30;
            let given = i128::from(instalment.amount.centimes()) * 100;
            prop_assert_eq!(instalment.amount.centimes() % 100, 0);
            prop_assert!(given <= exact && exact < given + 100 * 100);
        }
    }

    /// Pay that is given then taken back leaves no tax.
    #[test]
    fn arrears_come_back(reference in 0_i64..=40_000_000, arrears in 0_i64..=40_000_000, months in 1_u16..=36) {
        let on = Day::new(2026, 6, 30).unwrap();
        let case = IrgCase { status: IrgStatus::Ordinary, married: false, reduction: Decimal::ZERO };
        let run = |reference: Decimal, owed: Decimal| -> ArrearsIrg {
            arrears_irg(reference, owed, months, &case, on).unwrap()
        };
        let (reference, months) = (Decimal::new(reference, 2), Decimal::from(months));
        let per_month = Decimal::new(arrears, 2);
        let given = run(reference, per_month * months);
        let back = run(reference + per_month, -(per_month * months));
        prop_assert_eq!(given.tax, back.tax.negate());
        prop_assert!(!given.tax.is_negative());
    }
}
