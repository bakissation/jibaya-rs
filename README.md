# jibaya

What Algerian law fixes about a salary, by date, for Rust: the income tax withheld (**IRG**), arrears, social
contributions (**CNAS**, **CACOBATPH**), training taxes and the minimum wage (**SNMG**).

- **By date**: every table has the days it is in force and the article it comes from. A day that no text read covers is an error, never the nearest figure.
- **Exact**: decimals and whole centimes, no floating point. Bases are cut and taxes rounded as article 324 of the tax code says. An amount is taken to 15 decimals first, so that the noise of a division (30,009.999...96) does not lower a base by 10 DA.
- **Not the payment**: a tax collected is rounded to the dinar when it is paid (LF 2016 art. 36), which the crate does not do.
- **Explained**: a tax comes with its parts: cut base, brackets, abatement, relief, reduction.
- **Shared vectors**: the test cases give the law beside each figure, and the npm package [`@bakissation/jibaya`](https://www.npmjs.com/package/@bakissation/jibaya) runs the same files.

It is not legal advice: check the figures against the texts before you rely on them.

## Quick setup

```sh
cargo add jibaya dinar rust_decimal
```

```rust
use dinar::Dinar;
use jibaya::{Day, JibayaError};
use jibaya::salary::{IrgCase, IrgStatus, cnas, irg_scale, monthly_irg, southern_reduction};
use rust_decimal::Decimal;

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

Two readings to know:

- The exemption under 20,000 DA for disabled workers and retirees is given from 1 January 2008. Its text, LFC 2008 art. 3, gives no day of effect and came out in July 2008.
- A period of arrears under 15 days counts as null (article 128-3 c of the tax code), but `arrears_months` counts one month at least, because `arrears_irg` divides by them.

## Who maintains it

Built and maintained by **Abdelbaki Berkati**: [berkati.xyz](https://berkati.xyz), [@bakissation](https://github.com/bakissation).
The TypeScript twin is [bakissation/jibaya](https://github.com/bakissation/jibaya), the money type [`dinar`](https://crates.io/crates/dinar).
Licence: [MIT](https://github.com/bakissation/jibaya-rs/blob/main/LICENSE).
