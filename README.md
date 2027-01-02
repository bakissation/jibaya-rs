# jibaya

Algerian taxes for Rust. By year: **VAT** (TVA), stamp duty on cash (timbre), tax on profits (**IBS**), single tax on
turnover (**IFU**), late payment penalties, **CASNOS** and the income tax (**IRG**) outside salaries. By day, what the
law fixes about a salary: the IRG withheld, arrears, social contributions (**CNAS**, **CACOBATPH**), training taxes and
the minimum wage (**SNMG**).

- **By date**: every figure has its article, and the year or the days it is in force. A year or a day that no text read covers is an error: there is no default and never the nearest figure.
- **Exact**: decimals and whole centimes, no floating point. For a salary, bases are cut and taxes rounded as article 324 of the tax code says. An amount is taken to 15 decimals first, so that the noise of a division (30,009.999...96) does not lower a base by 10 DA.
- **To the centime** elsewhere, but for the instalments of the IBS, which their article cuts to the dinar, and the tax withheld on interest, to the nearest 10 DA and 10 DA at least (article 126). Rounding a return as article 324 says is left to the caller.
- **Not the payment**: a tax collected is rounded to the dinar when it is paid (LF 2016 art. 36), which the crate does not do.
- **Explained**: the tax on a salary comes with its parts: cut base, brackets, abatement, relief, reduction.
- **Shared vectors**: the test cases give the law beside each figure, and the npm package [`@bakissation/jibaya`](https://www.npmjs.com/package/@bakissation/jibaya) runs the same files.

It is not legal advice: check the figures against the texts before you rely on them.

## Quick setup

```sh
cargo add jibaya
```

The amounts are `Dinar` of [`dinar`](https://crates.io/crates/dinar) 0.2 and the decimals are `Decimal` of
[`rust_decimal`](https://crates.io/crates/rust_decimal) 1. Take both from here, as `jibaya::dinar` and
`jibaya::rust_decimal`: another version of `dinar` is another type.

```rust
use jibaya::dinar::Dinar;
use jibaya::rust_decimal::Decimal;
use jibaya::salary::{IrgCase, IrgStatus, cnas, irg_scale, monthly_irg, southern_reduction};
use jibaya::{Day, JibayaError};

fn main() -> Result<(), JibayaError> {
    let on = Day::new(2026, 6, 30).expect("a day");

    // 80,000 DA gross: 9 % for social security, then the tax on what is left.
    let shares = cnas(Dinar::from_dinars(80_000).expect("an amount"), on)?;
    assert_eq!(shares.employee.to_decimal_string(), "7200.00");

    let case = IrgCase { status: IrgStatus::Ordinary, married: false, reduction: Decimal::ZERO };
    let irg = monthly_irg(Decimal::from(72_800), &case, irg_scale(on)?)?;
    assert_eq!(irg.scale_tax, Decimal::from(13_456));
    assert_eq!(irg.abatement, Decimal::from(1_500));
    assert_eq!(irg.tax.to_decimal_string(), "11956.00");

    // The same pay in a wilaya of the south.
    let south = IrgCase { reduction: southern_reduction(on)?.share, ..case };
    let irg = monthly_irg(Decimal::from(72_800), &south, irg_scale(on)?)?;
    assert_eq!(irg.tax.to_decimal_string(), "5978.00");
    Ok(())
}
```

A business, by year:

```rust
use jibaya::dinar::Dinar;
use jibaya::{Cash, IbsActivity, JibayaError, ibs_due, ibs_instalments, may_deduct_vat, rates, stamp_duty, vat};

fn main() -> Result<(), JibayaError> {
    let da = |dinars| Dinar::from_dinars(dinars).expect("an amount");

    // 840,000 DA before tax, paid in cash.
    let tax = vat(da(840_000), rates(2026)?.vat.normal)?;
    assert_eq!(tax, da(159_600));
    assert_eq!(stamp_duty(da(999_600), 2026)?, da(19_992));
    assert!(may_deduct_vat(da(999_600), Cash::Yes, 2026)?);
    assert!(!may_deduct_vat(da(1_190_000), Cash::Yes, 2026)?);

    // A profit of 1,000,000 DA in trade, then what is paid in advance on it the year after, in June.
    let due = ibs_due(da(1_000_000), IbsActivity::Other, 2025)?;
    assert_eq!(due, da(260_000));
    let june = ibs_instalments(due, 2026)?[1];
    assert_eq!((june.day, june.month, june.amount), (20, 6, da(78_000)));

    // March comes before the return of 2025 and takes the tax of 2024, here 100,000 DA. June adds the 48,000 missing.
    let march = ibs_instalments(da(100_000), 2026)?[0];
    assert_eq!((march.day, march.month, march.amount), (20, 3, da(30_000)));

    assert_eq!(rates(2027), Err(JibayaError::UnknownYear(2027)));
    Ok(())
}
```

| Subject | Functions | Years read |
|---|---|---|
| The figures of a year | `rates` | 2025, 2026 |
| VAT, prorata, deduction of cash purchases | `vat`, `prorata`, `may_deduct_vat` | 2025, 2026 |
| Stamp duty on cash | `stamp_duty` | 2025, 2026 |
| Tax on profits | `ibs`, `ibs_due`, `ibs_withholding`, `ibs_instalments` | 2025, 2026 |
| Single tax on turnover | `ifu`, `ifu_due` | 2025, 2026 |
| Penalties | `late_payment_penalty`, `late_return_and_payment_penalty`, `insufficiency_penalty` | 2025, 2026 |
| Self-employed contribution | `casnos` | 2025, 2026 |
| Income tax outside salaries | `annual_irg`, `rental_irg`, `dividend_irg`, `interest_irg`, `real_estate_gain_irg`, `securities_gain_irg` | 2025, 2026 |

What is about a salary is in `jibaya::salary`:

| Subject | Functions | Days read |
|---|---|---|
| Monthly income tax | `irg_scale`, `irg_scale_by_id`, `monthly_irg` | 2003 to 2026 |
| Reduction of the south | `southern_reduction` | 2000 to 2029 |
| Pay that is not monthly | `non_monthly_irg` | 2010 to 2026 |
| Occasional intellectual work | `occasional_irg` | 2020 to 2026 |
| Arrears | `arrears_months`, `arrears_irg` | as the scales |
| Social contributions | `cnas_rates`, `cnas` | October 2015 to 2026 |
| Building trades | `building_shares` | March 1997 to 2026 |
| Training taxes | `training_taxes` | 2026 |
| Minimum wage | `minimum_wage` | 2012 to 2026 |
| Part of a pay that may be seized | `seizable` | 2012 to 2026 |
| Sick pay, its certificate, maternity leave | `sick_benefit`, `sick_note_days`, `maternity_leave` | 1997 to 2026 |
| Annual leave | `leave_rules` | 1997 to 2026 |

Readings to know:

- The stamp duty takes the rate of the whole sum, not a rate for each part of it (DGI circular 14 of 5 March 2025): 35,000 DA pay 525 and 350,000 pay 7,000.
- The instalment of the IBS in March is on the tax of the year before the last closed one (article 356-3 of the tax code): `ibs_instalments` takes the tax you give it.
- The credit note of an invoice whose VAT may not be deducted gives no VAT back. The code does not say it.
- The dividends taxed at 10 % in 2026 are those of an individual whose tax home is in Algeria. The 15 % of the others are not covered.
- The withholding on companies has four rates here. Not covered: sea transport 10 %, products of shares of a company without an establishment in Algeria 15 %, its gains on shares 20 %, and profits given out that already paid the IBS or are exempt 5 % (articles 150-2 and 150-3).
- The tax withheld on the interest of a company is to the centime: article 155 sends to articles 123 and 124, and not to article 126, which rounds.
- A prorata that is a whole percentage stays as it is. Only the others go up to the unit. It is taken to 12 decimals first, as the npm package does, against the noise of a division.
- The base of the CASNOS follows the reference wage of 18,000 DA a month, not the minimum wage in force, for what is due on 1 January 2025 and 2026. Décret exécutif 26-257 (JO 53 of 23 July 2026) takes the minimum wage for what is due after it, which `casnos` does not give.
- The exemption under 20,000 DA for disabled workers and retirees is given from 1 January 2008. Its text, LFC 2008 art. 3, gives no day of effect and came out in July 2008.
- The part of a pay that may be seized is one rate on the whole net, by its class: article 776 of the code of civil
  procedure says "pour tout salaire net". At six times the minimum wage a centime more takes the limit from 40 % to 50 %.
- `seizable` gives the limit of the law. What to do with an order that goes above it is not in the articles read.
- Loi 25-08 gives no day of effect for the maternity leave of 150 days: it is given from the day of its publication,
  22 July 2025, and not from one clear day later.
- Sick pay, its certificate and annual leave are given from 1997: their laws are of 1983, 1984 and 1990, and were read as
  they stand since the changes of 1996 and January 1997.
- The code of work does not say how long a "long sickness" is (article 47). `leave_rules` gives the most that it earns.
- A period of arrears under 15 days counts as null (article 128-3 c of the tax code), but `arrears_months` counts one month at least, because `arrears_irg` divides by them.

## Only in the npm package

Property tax (taxe foncière), registration duties, depreciation, indirect duties, and the helpers that put several taxes
together: payslip, gross from net, invoice, VAT return, yearly total of a self-employed person.

## Only here

The part of a pay that may be seized, sick pay, maternity leave and annual leave. The npm package does not have them yet, so
that `vectors/check.mjs` does not run `seizable.json`, `sick-pay.json` and `leave-rules.json`. The tests of the crate do.

## Who maintains it

Built and maintained by **Abdelbaki Berkati**: [berkati.xyz](https://berkati.xyz), [@bakissation](https://github.com/bakissation).
The TypeScript twin is [bakissation/jibaya](https://github.com/bakissation/jibaya), the money type [`dinar`](https://crates.io/crates/dinar).
Licence: [MIT](https://github.com/bakissation/jibaya-rs/blob/main/LICENSE).
