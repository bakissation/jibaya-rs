// Writes the vector files. The figures are worked by hand from the texts named beside them; the npm
// package has to give each one, or nothing is written.
//
//   node export.mjs [module]
import { writeFileSync } from 'node:fs';
import { FILES, answer, load, same } from './check.mjs';

const DISABLED = 'disabled-worker';
const RETIREE = 'general-scheme-retiree';
const UNKNOWN_DAY = { error: 'UNKNOWN_DAY' };
const INVALID_INPUT = { error: 'INVALID_INPUT' };

const LAW = {
  From2003: 'LF 2003 art. 14',
  From2005: 'LF 2003 art. 14',
  From2008: 'LF 2008 art. 5',
  From2010: 'LFC 2010 art. 2, 3',
  FromJune2020: 'LFC 2020 art. 9',
  From2021: 'LF 2021 art. 12',
  From2022: 'LF 2022 art. 31',
};
// The article was cut in numbered parts by LF 2022.
const article = (scale) => (scale === 'From2022' ? '104 II-3 a' : '104');
// CIDTA 68 d, until LF 2021 art. 8: nothing is due under this many dinars.
const EXEMPT = {
  From2003: { below: 12000, writtenBy: 'LF 1998 art. 8' },
  From2005: { below: 15000, writtenBy: 'LF 2005 art. 6' },
  From2008: { below: 20000, writtenBy: 'LFC 2008 art. 3' },
  From2010: { below: 20000, writtenBy: 'LFC 2008 art. 3' },
};

/** [cut base, tax of the scale, abatement, after the relief, after the reduction when there is one, tax] */
const parts = ([cutBase, scaleTax, abatement, afterRelief, ...rest]) => ({
  cutBase,
  scaleTax,
  abatement,
  afterRelief,
  afterReduction: rest.length === 2 ? rest[0] : afterRelief,
  tax: rest.at(-1),
});
const situation = ({ status = 'ordinary', married = false, reduction = '0' } = {}) => ({ status, married, reduction });
const irg = (scale, base, expect, options) => {
  const exempt = options?.status && EXEMPT[scale];
  const law = `CIDTA ${article(scale)}, 324-1; ${LAW[scale]}`;
  return {
    fn: 'monthlyIrg',
    args: { base, ...situation(options), scale },
    expect: Array.isArray(expect) ? parts(expect) : expect,
    law: exempt && Number(base) <= exempt.below ? `${law}; CIDTA 68 d; ${exempt.writtenBy}` : law,
  };
};
const arrears = (reference, amount, months, paidOn, expect, options, law = 'CIDTA 128-3 a, d') => ({
  fn: 'arrearsIrg',
  args: { reference, arrears: amount, months, ...situation(options), paidOn },
  expect: expect.error ? expect : { ...expect, with: parts(expect.with), without: parts(expect.without) },
  law,
});
const months = (owed, expect, law = 'CIDTA 128-3 c') => ({ fn: 'arrearsMonths', args: { owed }, expect, law });
const on = (fn, day, expect, law) => ({ fn, args: { on: day }, expect, law });
const flat = (fn, base, day, expect, law, more = {}) => ({ fn, args: { base, ...more, on: day }, expect, law });
const tax = (centimes) => ({ tax: centimes });

const cidta = (id) => ({ text: 'CIDTA', article: article(id), writtenBy: LAW[id] });
const exemption = (id, statuses) => ({
  statuses,
  from: 0,
  below: EXEMPT[id].below * 100,
  exempt: true,
  law: { text: 'CIDTA', article: '68 d', writtenBy: EXEMPT[id].writtenBy },
});
const scale = (id, from, to, brackets, exemptUpTo, abatements, reliefs) => ({
  fn: 'irgScaleById',
  args: { id },
  expect: { id, from, to, brackets, exemptUpTo, abatements, reliefs, law: cidta(id) },
  law: [...new Set([LAW[id], ...reliefs.map(({ law }) => law.writtenBy)])].join('; '),
});
// The scale of 2003 goes on in 2005: the row is new because of its relief.
const OPENS = { ...LAW, From2005: 'LF 2005 art. 6' };
const rowOn = (day, id) => on('irgScale', day, id ? { id } : UNKNOWN_DAY, id ? OPENS[id] : 'no text read');
const BRACKETS_2003 = [[500000, '10'], [1500000, '20'], [3000000, '30'], [9000000, '35'], [27000000, '40']];
const BY_FAMILY = { single: { percent: '10', least: 30000, most: 150000 }, married: { percent: '30', least: 40000, most: 150000 } };
const BRACKETS_2008 = [[1000000, '20'], [3000000, '30'], [12000000, '35']];
const FORTY = { percent: '40', least: 100000, most: 150000 };
const REDUCED = [DISABLED, RETIREE];
const share = (from, below, percent) => ({ statuses: REDUCED, from, below, share: { percent, most: 100000 }, law: cidta('From2010') });
const linear = (id, statuses, below, times, less) => ({ statuses, from: 3000000, below, linear: { times, less }, law: cidta(id) });

const FOUR = ['Illizi', 'Tindouf', 'Adrar', 'Tamanghasset'];
const NINE = [...FOUR, 'Timimoun', 'BordjBadjiMokhtar', 'InSalah', 'InGuezzam', 'Djanet'];
const south = (day, from, to, writtenBy, wilayas = FOUR, sectorsOut = ['hydrocarbons']) =>
  on('southernReduction', day, { share: '0.5', wilayas, sectorsOut, from, to, law: { text: 'LF 2000', article: '6', writtenBy } }, writtenBy);

const NON_MONTHLY = 'CIDTA 67-4, 104 II-3 b, 324-1';
const OCCASIONAL = 'CIDTA 67-5, 104 II-3 c, 324-1';
const TEACHING = { work: 'teaching-research-or-assistance' };
const OTHER = { work: 'other-intellectual' };

const CNAS = 'Décret 94-187 art. 2, written by décret exécutif 15-236 art. 1; housing fund: décret exécutif 94-186 art. 3';
const branch = (name, employer, employee, socialFund = '0') => ({ branch: name, employer, employee, socialFund });
const cnas = (base, day, expect) => ({
  fn: 'cnas',
  args: { base, on: day },
  expect: Array.isArray(expect)
    ? { employee: expect[0], employer: expect[1], socialFund: expect[2], housingFund: expect[3] }
    : expect,
  law: CNAS,
});
const BUILDING = 'Décret exécutif 97-46 art. 2, 3';
const building = (base, day, expect) => ({
  fn: 'buildingShares',
  args: { base, on: day },
  expect: Array.isArray(expect)
    ? { leave: expect[0], badWeatherEmployer: expect[1], badWeatherEmployee: expect[2] }
    : expect,
  law: BUILDING,
});
const training = (employees, payroll, trainingSpent, apprenticeshipSpent, expect, day = '2026-06-30') => ({
  fn: 'trainingTaxes',
  args: { payroll, trainingSpent, apprenticeshipSpent, employees, on: day },
  expect: Array.isArray(expect) ? { training: expect[0], apprenticeship: expect[1], trainingExempt: expect[2] } : expect,
  law: 'CIDTA 196 bis to 196 quinquiès',
});
const wage = (day, month, hour, from, to, decree) =>
  on('minimumWage', day, { month, hour, monthHours: '173.33', from, to, law: { text: decree, article: '1, 3', writtenBy: decree } }, decree);
const W2012 = [1800000, 10384, '2012-01-01', '2020-05-31', 'Décret présidentiel 11-407'];
const W2020 = [2000000, 11538, '2020-06-01', '2025-12-31', 'Décret présidentiel 21-137'];
const W2026 = [2400000, 13846, '2026-01-01', '2026-12-31', 'Décret présidentiel 26-01'];

const files = {
  'salary-irg': [
    // Everybody. The base is cut to 10 DA before the exemption is tested.
    irg('From2022', '0', [0, '0', '0', '0', 0]),
    irg('From2022', '9.99', [900, '0', '0', '0', 0]),
    irg('From2022', '29999.99', [2999000, '0', '0', '0', 0]),
    irg('From2022', '30000', [3000000, '0', '0', '0', 0]),
    irg('From2022', '30000.01', [3000000, '0', '0', '0', 0]),
    irg('From2022', '30009.99', [3000000, '0', '0', '0', 0]),
    irg('From2022', '30009.9999999999999996', [3001000, '2302.3', '1000', '7.7103', 770]),
    irg('From2022', '30010', [3001000, '2302.3', '1000', '7.7103', 770]),
    irg('From2022', '31000', [3100000, '2530', '1012', '587.1397', 58710]),
    irg('From2022', '32760', [3276000, '2934.8', '1173.92', '1239.5821', 123960]),
    irg('From2022', '34999.99', [3499000, '3447.7', '1379.08', '2066.2562', 206630]),
    irg('From2022', '35000', [3500000, '3450', '1380', '2070', 207000]),
    irg('From2022', '40000', [4000000, '4600', '1500', '3100', 310000]),
    irg('From2022', '40010', [4001000, '4602.7', '1500', '3102.7', 310270]),
    irg('From2022', '40950', [4095000, '4856.5', '1500', '3356.5', 335650]),
    irg('From2022', '72800', [7280000, '13456', '1500', '11956', 1195600]),
    irg('From2022', '80000', [8000000, '15400', '1500', '13900', 1390000]),
    irg('From2022', '80010', [8001000, '15403', '1500', '13903', 1390300]),
    irg('From2022', '160000', [16000000, '39400', '1500', '37900', 3790000]),
    irg('From2022', '160010', [16001000, '39403.3', '1500', '37903.3', 3790330]),
    irg('From2022', '320000', [32000000, '92200', '1500', '90700', 9070000]),
    irg('From2022', '320010', [32001000, '92203.5', '1500', '90703.5', 9070350]),
    // Disabled workers, retirees of the general scheme; the family counts for nothing since 2008.
    irg('From2022', '0', [0, '0', '0', '0', 0], { status: DISABLED }),
    irg('From2022', '30000', [3000000, '0', '0', '0', 0], { status: DISABLED }),
    irg('From2022', '30000.01', [3000000, '0', '0', '0', 0], { status: DISABLED }),
    irg('From2022', '30010', [3001000, '2302.3', '1000', '4.6689', 470], { status: DISABLED }),
    irg('From2022', '32760', [3276000, '2934.8', '1173.92', '703.8154', 70380], { status: DISABLED }),
    irg('From2022', '33333.33', [3333000, '3065.9', '1226.36', '823.7397', 82370], { status: DISABLED }),
    irg('From2022', '35000', [3500000, '3450', '1380', '1175.0968', 117510], { status: DISABLED }),
    irg('From2022', '40950', [4095000, '4856.5', '1500', '3136.482', 313650], { status: DISABLED }),
    irg('From2022', '42499.99', [4249000, '5272.3', '1500', '3770.4066', 377040], { status: DISABLED }),
    irg('From2022', '42500', [4250000, '5275', '1500', '3775', 377500], { status: DISABLED }),
    irg('From2022', '35000', [3500000, '3450', '1380', '1175.0968', 117510], { status: RETIREE }),
    irg('From2022', '42500', [4250000, '5275', '1500', '3775', 377500], { status: RETIREE }),
    irg('From2022', '40950', [4095000, '4856.5', '1500', '3356.5', 335650], { married: true }),
    // What is refused.
    irg('From2022', '-0.01', INVALID_INPUT),
    irg('From2022', '90071992547410', INVALID_INPUT),
    irg('From2022', '40000', INVALID_INPUT, { reduction: '1.01' }),
    irg('From2022', '40000', INVALID_INPUT, { reduction: '-0.5' }),
  ],
  'salary-irg-scales': [
    // Until 2007 the exemption names disabled workers only.
    scale('From2003', '2003-01-01', '2004-12-31', BRACKETS_2003, 0, BY_FAMILY, [exemption('From2003', [DISABLED])]),
    scale('From2005', '2005-01-01', '2007-12-31', BRACKETS_2003, 0, BY_FAMILY, [exemption('From2005', [DISABLED])]),
    scale('From2008', '2008-01-01', '2009-12-31', BRACKETS_2008, 0, FORTY, [exemption('From2008', REDUCED)]),
    scale('From2010', '2010-01-01', '2020-05-31', BRACKETS_2008, 0, FORTY,
        [exemption('From2010', REDUCED), share(2000000, 2500000, '80'), share(2500000, 3000000, '60'), share(3000000, 3500000, '30'), share(3500000, 4000000, '10')]),
    scale('FromJune2020', '2020-06-01', '2020-12-31', BRACKETS_2008, 3000000, FORTY,
        [linear('FromJune2020', ['ordinary'], 3500000, [8, 3], [20000, 3]), linear('FromJune2020', REDUCED, 4000000, [5, 3], [12500, 3])]),
    scale('From2021', '2021-01-01', '2021-12-31', BRACKETS_2008, 3000000, FORTY,
        [linear('From2021', ['ordinary'], 3500000, [8, 3], [20000, 3]), linear('From2021', REDUCED, 4250000, [5, 3], [12500, 3])]),
    scale('From2022', '2022-01-01', '2026-12-31', [[2000000, '23'], [4000000, '27'], [8000000, '30'], [16000000, '33'], [32000000, '35']], 3000000, FORTY,
        [linear('From2022', ['ordinary'], 3500000, [137, 51], [27925, 8]), linear('From2022', REDUCED, 4250000, [93, 61], [81213, 41])]),
    rowOn('2002-12-31'),
    rowOn('2003-01-01', 'From2003'),
    rowOn('2004-12-31', 'From2003'),
    rowOn('2005-01-01', 'From2005'),
    rowOn('2007-12-31', 'From2005'),
    rowOn('2008-01-01', 'From2008'),
    rowOn('2009-12-31', 'From2008'),
    rowOn('2010-01-01', 'From2010'),
    rowOn('2020-05-31', 'From2010'),
    rowOn('2020-06-01', 'FromJune2020'),
    rowOn('2020-12-31', 'FromJune2020'),
    rowOn('2021-01-01', 'From2021'),
    rowOn('2021-12-31', 'From2021'),
    rowOn('2022-01-01', 'From2022'),
    rowOn('2026-12-31', 'From2022'),
    rowOn('2027-01-01'),
    // Both sides of each bracket.
    irg('From2003', '5000', [500000, '0', '300', '0', 0]),
    irg('From2003', '5010', [501000, '1', '300', '0', 0]),
    irg('From2003', '15000', [1500000, '1000', '300', '700', 70000]),
    irg('From2003', '15010', [1501000, '1002', '300', '702', 70200]),
    irg('From2003', '30000', [3000000, '4000', '400', '3600', 360000]),
    irg('From2003', '30010', [3001000, '4003', '400.3', '3602.7', 360270]),
    irg('From2003', '90000', [9000000, '22000', '1500', '20500', 2050000]),
    irg('From2003', '90010', [9001000, '22003.5', '1500', '20503.5', 2050350]),
    irg('From2003', '270000', [27000000, '85000', '1500', '83500', 8350000]),
    irg('From2003', '270010', [27001000, '85004', '1500', '83504', 8350400]),
    irg('From2003', '32760', [3276000, '4828', '482.8', '4345.2', 434520]),
    irg('From2003', '45000', [4500000, '8500', '1500', '7000', 700000], { married: true }),
    irg('From2003', '8000', [800000, '300', '400', '0', 0], { married: true }),
    // The exemption stops at its limit, and leaves retirees out until 2008.
    irg('From2003', '11999.99', [1199000, '699', '300', '0', 0], { status: DISABLED }),
    irg('From2003', '11999.99', [1199000, '699', '300', '399', 39900], { status: RETIREE }),
    irg('From2003', '12000', [1200000, '700', '300', '400', 40000], { status: DISABLED }),
    irg('From2003', '12000', [1200000, '700', '400', '300', 30000], { status: DISABLED, married: true }),
    irg('From2005', '12000', [1200000, '700', '300', '0', 0], { status: DISABLED }),
    irg('From2005', '14999.99', [1499000, '999', '300', '0', 0], { status: DISABLED }),
    irg('From2005', '14999.99', [1499000, '999', '300', '699', 69900], { status: RETIREE }),
    irg('From2005', '15000', [1500000, '1000', '300', '700', 70000], { status: DISABLED }),
    irg('From2008', '10000', [1000000, '0', '1000', '0', 0]),
    irg('From2008', '10010', [1001000, '2', '1000', '0', 0]),
    irg('From2008', '15000', [1500000, '1000', '1000', '0', 0]),
    irg('From2008', '15010', [1501000, '1002', '1000', '2', 200]),
    irg('From2008', '30000', [3000000, '4000', '1500', '2500', 250000]),
    irg('From2008', '30010', [3001000, '4003', '1500', '2503', 250300]),
    irg('From2008', '120000', [12000000, '31000', '1500', '29500', 2950000]),
    irg('From2008', '120010', [12001000, '31003.5', '1500', '29503.5', 2950350]),
    irg('From2008', '32760', [3276000, '4828', '1500', '3328', 332800], { status: DISABLED }),
    irg('From2008', '19999.99', [1999000, '1998', '1000', '0', 0], { status: DISABLED }),
    irg('From2010', '19999.99', [1999000, '1998', '1000', '0', 0], { status: DISABLED }),
    irg('From2010', '20000', [2000000, '2000', '1000', '200', 20000], { status: DISABLED }),
    irg('From2010', '24999.99', [2499000, '2998', '1199.2', '798.8', 79880], { status: DISABLED }),
    irg('From2010', '25000', [2500000, '3000', '1200', '800', 80000], { status: DISABLED }),
    // 60 % of 2,498 is over the 1,000 DA that may come off.
    irg('From2010', '29999.99', [2999000, '3998', '1500', '1498', 149800], { status: DISABLED }),
    irg('From2010', '30000', [3000000, '4000', '1500', '1750', 175000], { status: DISABLED }),
    irg('From2010', '32760', [3276000, '4828', '1500', '2329.6', 232960], { status: DISABLED }),
    irg('From2010', '34999.99', [3499000, '5497', '1500', '2997', 299700], { status: DISABLED }),
    irg('From2010', '35000', [3500000, '5500', '1500', '3600', 360000], { status: DISABLED }),
    irg('From2010', '39999.99', [3999000, '6997', '1500', '4947.3', 494730], { status: DISABLED }),
    irg('From2010', '40000', [4000000, '7000', '1500', '5500', 550000], { status: DISABLED }),
    irg('FromJune2020', '30000.01', [3000000, '0', '0', '0', 0]),
    irg('FromJune2020', '30010', [3001000, '4003', '1500', '8', 800]),
    irg('FromJune2020', '34999.99', [3499000, '5497', '1500', '3992', 399200]),
    irg('FromJune2020', '35000', [3500000, '5500', '1500', '4000', 400000]),
    irg('FromJune2020', '39999.99', [3999000, '6997', '1500', '4995', 499500], { status: DISABLED }),
    irg('FromJune2020', '40000', [4000000, '7000', '1500', '5500', 550000], { status: DISABLED }),
    irg('From2021', '40000', [4000000, '7000', '1500', '5000', 500000], { status: DISABLED }),
    irg('From2021', '42499.99', [4249000, '7747', '1500', '6245', 624500], { status: DISABLED }),
    irg('From2021', '42500', [4250000, '7750', '1500', '6250', 625000], { status: DISABLED }),
  ],
  'salary-irg-south': [
    irg('From2022', '30000', [3000000, '0', '0', '0', 0], { reduction: '0.5' }),
    irg('From2022', '30010', [3001000, '2302.3', '1000', '7.7103', '3.8551', 390], { reduction: '0.5' }),
    irg('From2022', '35000', [3500000, '3450', '1380', '2070', '1035', 103500], { reduction: '0.5' }),
    irg('From2022', '40030', [4003000, '4608.1', '1500', '3108.1', '1554.05', 155410], { reduction: '0.5' }),
    irg('From2022', '40050', [4005000, '4613.5', '1500', '3113.5', '1556.75', 155680], { reduction: '0.5' }),
    irg('From2022', '100000', [10000000, '21400', '1500', '19900', '9950', 995000], { reduction: '0.5' }),
    on('southernReduction', '1999-12-31', UNKNOWN_DAY, 'no text read'),
    south('2000-01-01', '2000-01-01', '2004-12-31', 'LF 2000 art. 6'),
    south('2005-01-01', '2005-01-01', '2009-12-31', 'LF 2005 art. 16'),
    south('2010-01-01', '2010-01-01', '2012-12-31', 'LF 2010 art. 15'),
    south('2013-06-15', '2013-01-01', '2014-12-31', 'LF 2013 art. 21', FOUR, ['hydrocarbons', 'mines']),
    south('2015-06-15', '2015-01-01', '2019-12-31', 'LF 2015 art. 17'),
    south('2019-06-15', '2015-01-01', '2019-12-31', 'LF 2015 art. 17'),
    south('2020-01-01', '2020-01-01', '2024-12-31', 'LFC 2020 art. 32', NINE),
    south('2025-01-01', '2025-01-01', '2029-12-31', 'LF 2025 art. 124', NINE),
    south('2029-12-31', '2025-01-01', '2029-12-31', 'LF 2025 art. 124', NINE),
    on('southernReduction', '2030-01-01', UNKNOWN_DAY, 'no text read'),
  ],
  'salary-irg-flat': [
    flat('nonMonthlyIrg', '0', '2026-06-30', tax(0), NON_MONTHLY),
    flat('nonMonthlyIrg', '9.99', '2026-06-30', tax(90), NON_MONTHLY),
    flat('nonMonthlyIrg', '54600', '2026-06-30', tax(546000), NON_MONTHLY),
    flat('nonMonthlyIrg', '18200', '2026-06-30', tax(182000), NON_MONTHLY),
    flat('nonMonthlyIrg', '12345.67', '2026-06-30', tax(123400), NON_MONTHLY),
    flat('nonMonthlyIrg', '1000.05', '2026-06-30', tax(10000), NON_MONTHLY),
    flat('nonMonthlyIrg', '-0.01', '2026-06-30', INVALID_INPUT, NON_MONTHLY),
    flat('nonMonthlyIrg', '54600', '2009-12-31', UNKNOWN_DAY, 'no text read'),
    flat('nonMonthlyIrg', '54600', '2010-01-01', tax(546000), 'LF 2010 art. 6'),
    flat('nonMonthlyIrg', '54600', '2026-12-31', tax(546000), NON_MONTHLY),
    flat('nonMonthlyIrg', '54600', '2027-01-01', UNKNOWN_DAY, 'no text read'),
    flat('occasionalIrg', '40000', '2026-06-30', tax(400000), OCCASIONAL, TEACHING),
    flat('occasionalIrg', '40000', '2026-06-30', tax(600000), OCCASIONAL, OTHER),
    flat('occasionalIrg', '9.99', '2026-06-30', tax(140), OCCASIONAL, OTHER),
    flat('occasionalIrg', '-0.01', '2026-06-30', INVALID_INPUT, OCCASIONAL, TEACHING),
    flat('occasionalIrg', '40000', '2019-12-31', UNKNOWN_DAY, 'one rate of 10 % up to a yearly limit: another rule', TEACHING),
    flat('occasionalIrg', '40000', '2020-01-01', tax(600000), 'LF 2020 art. 17', OTHER),
    flat('occasionalIrg', '40000', '2026-12-31', tax(400000), OCCASIONAL, TEACHING),
    flat('occasionalIrg', '40000', '2027-01-01', UNKNOWN_DAY, 'no text read', OTHER),
  ],
  'salary-arrears': [
    months([['2026-03-10', '2026-06-20']], { months: 4 }),
    months([['2026-03-17', '2026-03-31']], { months: 1 }),
    months([['2026-03-18', '2026-03-31']], { months: 1 }),
    months([['2026-03-18', '2026-06-14']], { months: 2 }),
    months([['2026-02-14', '2026-02-28']], { months: 1 }),
    // February has 15 days from the 14th, and from the 15th in a leap year.
    months([['2026-02-14', '2026-03-31']], { months: 2 }),
    months([['2026-02-15', '2026-03-31']], { months: 1 }),
    months([['2024-02-15', '2024-03-31']], { months: 2 }),
    // Two periods in one month are added up; a day given twice counts once.
    months([['2026-03-01', '2026-03-07'], ['2026-03-24', '2026-03-31'], ['2026-04-01', '2026-04-30']], { months: 2 }),
    months([['2026-03-01', '2026-03-10'], ['2026-03-05', '2026-03-14'], ['2026-04-01', '2026-04-30']], { months: 1 }),
    months([['2025-12-01', '2026-01-31']], { months: 2 }),
    months([], INVALID_INPUT),
    months([['2026-03-31', '2026-03-01']], INVALID_INPUT),
    months([['0001-01-01', '5462-03-31']], { months: 65535 }, 'CIDTA 128-3 c: 5,461 years of 12 months, and 3'),
    months([['0001-01-01', '5462-04-30']], INVALID_INPUT, 'one month more than the 65,535 of the answer'),
    arrears('40950', '27300', 3, '2026-06-30', { perMonth: '9100', with: [5005000, '7313.5', '1500', '5813.5', 581350], without: [4095000, '4856.5', '1500', '3356.5', 335650], tax: 737100 }),
    arrears('30000', '10920', 4, '2026-06-30', { perMonth: '2730', with: [3273000, '2927.9', '1171.16', '1228.4609', 122850], without: [3000000, '0', '0', '0', 0], tax: 491400 }),
    arrears('30000', '10920', 12, '2026-06-30', { perMonth: '910', with: [3091000, '2509.3', '1003.72', '553.7762', 55380], without: [3000000, '0', '0', '0', 0], tax: 664560 }),
    arrears('32760', '16380', 3, '2026-06-30', { perMonth: '5460', with: [3822000, '4190.6', '1500', '2690.6', 269060], without: [3276000, '2934.8', '1173.92', '1239.5821', 123960], tax: 435300 }),
    arrears('40950', '9100', 1, '2026-06-30', { perMonth: '9100', with: [5005000, '7313.5', '1500', '5813.5', 581350], without: [4095000, '4856.5', '1500', '3356.5', 335650], tax: 245700 }),
    arrears('40950', '-8190', 3, '2026-06-30', { perMonth: '-2730', with: [3822000, '4190.6', '1500', '2690.6', 269060], without: [4095000, '4856.5', '1500', '3356.5', 335650], tax: -199770 }),
    arrears('32760', '16380', 3, '2026-06-30', { perMonth: '5460', with: [3822000, '4190.6', '1500', '2121.2574', 212130], without: [3276000, '2934.8', '1173.92', '703.8154', 70380], tax: 425250 }, { status: DISABLED }),
    arrears('40950', '27300', 3, '2026-06-30', { perMonth: '9100', with: [5005000, '7313.5', '1500', '5813.5', '2906.75', 290680], without: [4095000, '4856.5', '1500', '3356.5', '1678.25', 167830], tax: 368550 }, { reduction: '0.5' }),
    arrears('40950', '27300', 3, '2022-01-31', { perMonth: '9100', with: [5005000, '7313.5', '1500', '5813.5', 581350], without: [4095000, '4856.5', '1500', '3356.5', 335650], tax: 737100 }),
    arrears('40950', '27300', 3, '2021-12-31', { perMonth: '9100', with: [5005000, '10015', '1500', '8515', 851500], without: [4095000, '7285', '1500', '5785', 578500], tax: 819000 }),
    arrears('1000', '-9000', 3, '2026-06-30', { perMonth: '-3000', with: [0, '0', '0', '0', 0], without: [100000, '0', '0', '0', 0], tax: 0 }),
    arrears('40950', '27300', 0, '2026-06-30', INVALID_INPUT),
    arrears('-0.01', '27300', 3, '2026-06-30', INVALID_INPUT),
    arrears('40950', '27300', 3, '2027-01-01', UNKNOWN_DAY),
    arrears('0', '270000000000000', 3, '2026-06-30', INVALID_INPUT, {},
        'CIDTA 128-3 a: 3 x 31,499,999,978,700 DA of tax, over the 90,071,992,547,409.91 that an amount holds'),
  ],
  cnas: [
    on('cnasRates', '2015-09-30', UNKNOWN_DAY, 'no text read'),
    on('cnasRates', '2015-10-01', {
        branches: [
          branch('social-insurance', '11.5', '1.5'),
          branch('work-accidents', '1.25', '0'),
          branch('pension', '11', '6.75', '0.5'),
          branch('unemployment', '1', '0.5'),
          branch('early-retirement', '0.25', '0.25'),
        ],
        housingFund: '0.5',
        from: '2015-10-01',
        to: '2026-12-31',
        law: { text: 'Décret 94-187', article: '2', writtenBy: 'Décret exécutif 15-236 art. 1' },
    }, CNAS),
    on('cnasRates', '2027-01-01', UNKNOWN_DAY, 'no text read'),
    cnas(0, '2026-06-30', [0, 0, 0, 0]),
    cnas(2400000, '2026-06-30', [216000, 600000, 12000, 12000]),
    cnas(4500000, '2026-06-30', [405000, 1125000, 22500, 22500]),
    cnas(4500005, '2026-06-30', [405000, 1125001, 22500, 22500]),
    cnas(4500006, '2026-06-30', [405001, 1125002, 22500, 22500]),
    cnas(4000050, '2026-06-30', [360005, 1000013, 20000, 20000]),
    cnas(10000000, '2026-06-30', [900000, 2500000, 50000, 50000]),
    // A base taken back gives the contributions back.
    cnas(-4000050, '2026-06-30', [-360005, -1000013, -20000, -20000]),
    cnas(4500000, '2015-09-30', UNKNOWN_DAY),
    cnas(4500000, '2027-01-01', UNKNOWN_DAY),
  ],
  building: [
    building(0, '2026-06-30', [0, 0, 0]),
    building(4500000, '2026-06-30', [549450, 16875, 16875]),
    building(2400000, '2026-06-30', [293040, 9000, 9000]),
    building(4318182, '2026-06-30', [527250, 16193, 16193]),
    building(4000050, '2026-06-30', [488406, 15000, 15000]),
    building(-4318182, '2026-06-30', [-527250, -16193, -16193]),
    building(4500000, '1997-02-28', UNKNOWN_DAY),
    building(4500000, '1997-03-01', [549450, 16875, 16875]),
    building(4500000, '2027-01-01', UNKNOWN_DAY),
  ],
  'training-taxes': [
    training(25, 600000000, 0, 0, [6000000, 6000000, false]),
    training(25, 600000000, 2500000, 0, [3500000, 6000000, false]),
    training(25, 600000000, 6000000, 6000000, [0, 0, false]),
    training(25, 600000000, 7500000, 6000000, [0, 0, false]),
    training(19, 600000000, 0, 0, [0, 6000000, true]),
    training(20, 600000000, 0, 0, [6000000, 6000000, false]),
    training(20, 0, 0, 0, [0, 0, false]),
    training(20, -1, 0, 0, INVALID_INPUT),
    training(20, 600000000, -1, 0, INVALID_INPUT),
    training(20, 600000000, 0, -1, INVALID_INPUT),
    training(25, 600000000, 0, 0, UNKNOWN_DAY, '2025-12-31'),
    training(25, 600000000, 0, 0, [6000000, 6000000, false], '2026-01-01'),
    training(25, 600000000, 0, 0, UNKNOWN_DAY, '2027-01-01'),
  ],
  'minimum-wage': [
    on('minimumWage', '2011-12-31', UNKNOWN_DAY, 'no text read'),
    wage('2012-01-01', ...W2012),
    wage('2020-05-31', ...W2012),
    wage('2020-06-01', ...W2020),
    wage('2025-12-31', ...W2020),
    wage('2026-01-01', ...W2026),
    wage('2026-12-31', ...W2026),
    on('minimumWage', '2027-01-01', UNKNOWN_DAY, 'no text read'),
  ],
};

const npm = await load();
for (const name of FILES) {
  const cases = files[name];
  for (const vector of cases) {
    const got = answer(npm, vector);
    if (!same(got, vector.expect)) throw new Error(`${name}: got ${JSON.stringify(got)} for ${JSON.stringify(vector)}`);
  }
  const keys = cases.map(({ fn, args }) => JSON.stringify([fn, args]));
  const twice = keys.find((key, i) => keys.indexOf(key) !== i);
  if (twice) throw new Error(`${name}: given twice: ${twice}`);
  const lines = cases.map((vector) => `    ${JSON.stringify(vector)}`).join(',\n');
  writeFileSync(new URL(`${name}.json`, import.meta.url), `{\n  "cases": [\n${lines}\n  ]\n}\n`);
}
