# Changelog

## 0.1.1

- The part of a salary that may be seized, sick pay and the days to send its certificate, maternity leave, and what the
  law fixes about annual leave: `seizable`, `sick_benefit`, `sick_note_days`, `maternity_leave`, `leave_rules`.

## 0.1.0

- The taxes of a year, 2025 and 2026: `rates`, VAT and its prorata, deduction of cash purchases, stamp duty on cash, IBS
  with its minimum and three instalments, IFU, penalties, CASNOS, and the income tax outside salaries. A year that was
  not read is `UnknownYear`.
- Not covered, and only in the npm package: property tax, registration duties, depreciation, indirect duties, and the
  helpers that put several taxes together.

- The amounts are `Dinar` of `dinar` 0.2 and the decimals `Decimal` of `rust_decimal` 1. Both crates are part of the API
  and are given again as `jibaya::dinar` and `jibaya::rust_decimal`: what breaks in one breaks here.

- The salary part: income tax scales and reliefs since 2003, reduction of the south, pay that is not monthly,
  occasional work, arrears, social contributions, building trades, training taxes, minimum wage.
- Each scale and each relief names its article, and the rows cannot be built outside the crate.
- The enums and the results are `#[non_exhaustive]`, for the next law. A case that a caller does not know must be an error
  there, never an amount. What a caller builds, `IrgCase` and `HalfYear`, stays open.
