# Changelog

## 0.1.0

- The taxes of a year, 2025 and 2026: `rates`, VAT and its prorata, deduction of cash purchases, stamp duty on cash, IBS
  with its minimum and three instalments, IFU, penalties, CASNOS, and the income tax outside salaries. A year that was
  not read is `UnknownYear`.
- Not covered, and only in the npm package: property tax, registration duties, depreciation, indirect duties, and the
  helpers that put several taxes together.

- The salary part: income tax scales and reliefs since 2003, reduction of the south, pay that is not monthly,
  occasional work, arrears, social contributions, building trades, training taxes, minimum wage.
- Each scale and each relief names its article, and the rows cannot be built outside the crate.
