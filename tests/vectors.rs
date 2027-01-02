//! The cases of `vectors/*.json`, which the npm package runs too (`vectors/check.mjs`).

use std::fs;
use std::path::Path;

use dinar::Dinar;
use jibaya::salary::{
    Abatement, Abatements, Branch, Debt, ExcludedSector, HalfYear, IrgCase, IrgScale, IrgStatus,
    LawRef, MonthlyIrg, OccasionalWork, Relief, ReliefRule, ScaleId, Sickness, SouthernWilaya,
    Validity, arrears_irg, arrears_months, building_shares, cnas, cnas_rates, irg_scale,
    irg_scale_by_id, leave_rules, maternity_leave, minimum_wage, monthly_irg, non_monthly_irg,
    occasional_irg, seizable, sick_benefit, sick_note_days, southern_reduction, training_taxes,
};
use jibaya::{
    Cash, Day, IbsActivity, IbsWithholding, IfuActivity, InterestKind, JibayaError, RentalUse,
    annual_irg, casnos, dividend_irg, ibs, ibs_due, ibs_instalments, ibs_withholding, ifu, ifu_due,
    insufficiency_penalty, interest_irg, late_payment_penalty, late_return_and_payment_penalty,
    may_deduct_vat, prorata, rates, real_estate_gain_irg, rental_irg, securities_gain_irg,
    stamp_duty, vat,
};
use rust_decimal::{Decimal, RoundingStrategy};
use serde_json::{Value, json};

#[test]
fn salary_irg() {
    run("salary-irg");
}

#[test]
fn older_scales() {
    run("salary-irg-scales");
}

#[test]
fn south() {
    run("salary-irg-south");
}

#[test]
fn flat() {
    run("salary-irg-flat");
}

#[test]
fn arrears() {
    run("salary-arrears");
}

#[test]
fn contributions() {
    for file in ["cnas", "building", "training-taxes", "minimum-wage"] {
        run(file);
    }
}

#[test]
fn leave_sickness_and_seizures() {
    for file in ["leave-rules", "sick-pay", "seizable"] {
        run(file);
    }
}

#[test]
fn vat_and_stamp() {
    run("vat");
    run("stamp");
}

#[test]
fn business_taxes() {
    for file in ["ibs", "ifu", "casnos"] {
        run(file);
    }
}

#[test]
fn penalties() {
    run("penalties");
}

#[test]
fn irg_outside_salaries() {
    run("irg");
}

fn run(file: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("vectors/{file}.json"));
    let vectors: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    let cases = vectors["cases"].as_array().unwrap();
    assert!(!cases.is_empty(), "{file} has no case");
    let mut faults = Vec::new();
    for case in cases {
        let got = answer(case["fn"].as_str().unwrap(), &case["args"])
            .unwrap_or_else(|error| json!({ "error": error.code() }));
        if got != case["expect"] {
            faults.push(format!("{file}: got {got} for {case}"));
        }
    }
    println!("{file}: {} cases", cases.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

fn answer(function: &str, args: &Value) -> Result<Value, JibayaError> {
    let decimal = |name: &str| args[name].as_str().unwrap().parse::<Decimal>().unwrap();
    let amount = |name: &str| Dinar::from_centimes(args[name].as_i64().unwrap()).unwrap();
    let whole = |name: &str| args[name].as_u64().unwrap();
    let on = |name: &str| day(&args[name]);
    let case = || IrgCase {
        status: status(args["status"].as_str().unwrap()),
        married: args["married"].as_bool().unwrap(),
        reduction: decimal("reduction"),
    };
    let tax = |tax: Dinar| json!({ "tax": tax.centimes() });
    let year = || args["year"].as_i64().unwrap().try_into().unwrap();
    let word = |name: &str| args[name].as_str().unwrap();
    let flag = |name: &str| args[name].as_bool().unwrap();

    Ok(match function {
        "monthlyIrg" => {
            let scale = irg_scale_by_id(scale_id(args["scale"].as_str().unwrap()));
            irg(&monthly_irg(decimal("base"), &case(), scale)?)
        }
        "irgScale" => json!({ "id": format!("{:?}", irg_scale(on("on"))?.id) }),
        "irgScaleById" => scale(irg_scale_by_id(scale_id(args["id"].as_str().unwrap()))),
        "southernReduction" => {
            let found = southern_reduction(on("on"))?;
            let fields = json!({
                "share": text(found.share),
                "wilayas": found.wilayas.iter().map(wilaya).collect::<Vec<_>>(),
                "sectorsOut": found.sectors_out.iter().map(sector).collect::<Vec<_>>(),
            });
            row(fields, &found.validity, &found.law)
        }
        "nonMonthlyIrg" => tax(non_monthly_irg(decimal("base"), on("on"))?),
        "occasionalIrg" => {
            let work = match args["work"].as_str().unwrap() {
                "teaching-research-or-assistance" => OccasionalWork::TeachingResearchOrAssistance,
                "other-intellectual" => OccasionalWork::OtherIntellectual,
                work => panic!("unknown work {work}"),
            };
            tax(occasional_irg(decimal("base"), work, on("on"))?)
        }
        "arrearsMonths" => {
            let owed: Vec<(Day, Day)> = args["owed"]
                .as_array()
                .unwrap()
                .iter()
                .map(|period| (day(&period[0]), day(&period[1])))
                .collect();
            json!({ "months": arrears_months(&owed)? })
        }
        "arrearsIrg" => {
            let months = whole("months").try_into().unwrap();
            let (reference, owed) = (decimal("reference"), decimal("arrears"));
            let found = arrears_irg(reference, owed, months, &case(), on("paidOn"))?;
            json!({
                "perMonth": four(found.per_month),
                "with": irg(&found.with),
                "without": irg(&found.without),
                "tax": found.tax.centimes(),
            })
        }
        "cnasRates" => {
            let found = cnas_rates(on("on"))?;
            let branches: Vec<Value> = found
                .branches
                .iter()
                .map(|row| {
                    json!({
                        "branch": branch(row.branch),
                        "employer": text(row.employer),
                        "employee": text(row.employee),
                        "socialFund": text(row.social_fund),
                    })
                })
                .collect();
            let fields = json!({ "branches": branches, "housingFund": text(found.housing_fund) });
            row(fields, &found.validity, &found.law)
        }
        "cnas" => {
            let shares = cnas(amount("base"), on("on"))?;
            json!({
                "employee": shares.employee.centimes(),
                "employer": shares.employer.centimes(),
                "socialFund": shares.social_fund.centimes(),
                "housingFund": shares.housing_fund.centimes(),
            })
        }
        "buildingShares" => {
            let shares = building_shares(amount("base"), on("on"))?;
            json!({
                "leave": shares.leave.centimes(),
                "badWeatherEmployer": shares.bad_weather_employer.centimes(),
                "badWeatherEmployee": shares.bad_weather_employee.centimes(),
            })
        }
        "trainingTaxes" => {
            let half_year = HalfYear {
                payroll: amount("payroll"),
                training_spent: amount("trainingSpent"),
                apprenticeship_spent: amount("apprenticeshipSpent"),
                employees: whole("employees").try_into().unwrap(),
            };
            let due = training_taxes(&half_year, on("on"))?;
            json!({
                "training": due.training.centimes(),
                "apprenticeship": due.apprenticeship.centimes(),
                "trainingExempt": due.training_exempt,
            })
        }
        "minimumWage" => {
            let found = minimum_wage(on("on"))?;
            let fields = json!({
                "month": found.month.centimes(),
                "hour": found.hour.centimes(),
                "monthHours": text(found.month_hours),
            });
            row(fields, &found.validity, &found.law)
        }
        "seizable" => {
            let debt = match word("debt") {
                "ordinary" => Debt::Ordinary,
                "maintenance" => Debt::Maintenance,
                debt => panic!("unknown debt {debt}"),
            };
            let found = seizable(amount("net"), debt, on("on"))?;
            json!({ "percent": text(found.percent), "limit": found.limit.centimes() })
        }
        "sickBenefit" => {
            let sickness = match word("sickness") {
                "ordinary" => Sickness::Ordinary,
                "long-or-in-hospital" => Sickness::LongOrInHospital,
                sickness => panic!("unknown sickness {sickness}"),
            };
            let days = whole("days").try_into().unwrap();
            let benefit = sick_benefit(amount("netMonth"), days, sickness, on("on"))?;
            json!({ "benefit": benefit.centimes() })
        }
        "sickNoteDays" => json!({ "days": sick_note_days(on("on"))? }),
        "maternityLeave" => {
            let found = maternity_leave(on("on"))?;
            row(json!({ "days": found.days }), &found.validity, &found.law)
        }
        "leaveRules" => {
            let found = leave_rules(on("on"))?;
            let fields = json!({
                "month": text(found.month),
                "year": text(found.year),
                "workingDaysOfAMonth": found.working_days_of_a_month,
                "weeksOfAMonth": found.weeks_of_a_month,
                "hoursOfAMonth": found.hours_of_a_month,
                "firstMonthOver": found.first_month_over,
                "longSickness": text(found.long_sickness),
                "familyEventDays": found.family_event_days,
            });
            row(fields, &found.validity, &found.law)
        }
        "getRates" => figures(word("of"), year())?,
        "computeVAT" => tax(vat(amount("base"), decimal("rate"))?),
        "vatDeductibleProrata" => {
            json!({ "deductible": prorata(amount("vat"), decimal("percent"))?.centimes() })
        }
        "isVATDeductible" => {
            let cash = match word("cash") {
                "no" => Cash::No,
                "yes" => Cash::Yes,
                "banked" => Cash::Banked,
                cash => panic!("unknown payment {cash}"),
            };
            json!({ "deductible": may_deduct_vat(amount("inclTax"), cash, year())? })
        }
        "computeStampDuty" => json!({ "duty": stamp_duty(amount("cash"), year())?.centimes() }),
        "computeIBS" => tax(ibs(amount("profit"), ibs_activity(args), year())?),
        "corporateTaxDue" => {
            let due = match word("regime") {
                "IBS" => ibs_due(amount("base"), ibs_activity(args), year())?,
                "IFU" => ifu_due(amount("base"), ifu_activity(word("activity")), year())?,
                regime => panic!("unknown regime {regime}"),
            };
            json!({ "due": due.centimes() })
        }
        "computeIBSWithholding" => {
            let kind = match word("kind") {
                "interest" => IbsWithholding::Interest,
                "anonymous-securities" => IbsWithholding::AnonymousSecurities,
                "management" => IbsWithholding::Management,
                "foreign-services" => IbsWithholding::ForeignServices,
                kind => panic!("unknown income {kind}"),
            };
            tax(ibs_withholding(amount("amount"), kind, year())?)
        }
        "ibsInstallments" => {
            let due: Vec<Value> = ibs_instalments(amount("reference"), year())?
                .iter()
                .map(|due| json!([due.month, due.day, due.amount.centimes()]))
                .collect();
            json!({ "instalments": due })
        }
        "computeIFU" => tax(ifu(
            amount("turnover"),
            ifu_activity(word("activity")),
            year(),
        )?),
        "computeLatePaymentPenalty" => {
            let penalty = if flag("lateReturn") {
                assert_eq!(whole("months"), 0, "15 % ends with the month");
                late_return_and_payment_penalty(amount("tax"), year())?
            } else {
                let months = whole("months").try_into().unwrap();
                late_payment_penalty(amount("tax"), months, year())?
            };
            json!({ "penalty": penalty.centimes() })
        }
        "computeInsufficiencyPenalty" => {
            json!({ "penalty": insufficiency_penalty(amount("evaded"), year())?.centimes() })
        }
        "casnos" => {
            json!({ "contribution": casnos(amount("annualIncome"), year())?.centimes() })
        }
        "computeIRG" => tax(annual_irg(amount("taxable"), flag("jointFiling"), year())?),
        "computeRentalIRG" => {
            let usage = match word("use") {
                "habitation" => RentalUse::Home,
                "commercial" => RentalUse::Business,
                "non-bati" => RentalUse::Land,
                "agricultural" => RentalUse::Farm,
                usage => panic!("unknown use {usage}"),
            };
            tax(rental_irg(amount("grossRent"), usage, year())?)
        }
        "computeDividendTax" => tax(dividend_irg(amount("amount"), year())?),
        "computeInterestTax" => {
            let kind = match word("kind") {
                "claim" => InterestKind::Claim,
                "anonymous-securities" => InterestKind::AnonymousSecurities,
                "savings" => InterestKind::Savings,
                kind => panic!("unknown interest {kind}"),
            };
            tax(interest_irg(amount("amount"), kind, year())?)
        }
        "computeRealEstateGainTax" => tax(real_estate_gain_irg(
            amount("gain"),
            flag("mainHome"),
            year(),
        )?),
        "computeSecuritiesGainTax" => tax(securities_gain_irg(
            amount("gain"),
            flag("reinvested"),
            year(),
        )?),
        _ => panic!("unknown function {function}"),
    })
}

fn ibs_activity(args: &Value) -> IbsActivity {
    let reinvested = args.get("reinvested").and_then(Value::as_i64);
    match args["activity"].as_str().unwrap() {
        "production" => IbsActivity::Production {
            reinvested: Dinar::from_centimes(reinvested.unwrap_or(0)).unwrap(),
        },
        _ if reinvested.is_some() => panic!("only a production reinvests: {args}"),
        "construction" => IbsActivity::Construction,
        "tourism" => IbsActivity::Tourism,
        "other" => IbsActivity::Other,
        activity => panic!("unknown activity {activity}"),
    }
}

fn ifu_activity(name: &str) -> IfuActivity {
    match name {
        "goods" => IfuActivity::Goods,
        "services" => IfuActivity::Services,
        "auto-entrepreneur" => IfuActivity::AutoEntrepreneur,
        activity => panic!("unknown activity {activity}"),
    }
}

/// The figures of a year for one subject.
fn figures(of: &str, year: i16) -> Result<Value, JibayaError> {
    let found = rates(year)?;
    assert_eq!(found.year, year);
    Ok(match of {
        "vat" => json!({
            "normal": text(found.vat.normal),
            "reduced": text(found.vat.reduced),
            "cashLimit": found.vat.cash_limit.centimes(),
        }),
        "stamp" => {
            let bands: Vec<Value> = found
                .stamp
                .bands
                .iter()
                .map(|band| json!([band.above.centimes(), band.per_hundred.centimes()]))
                .collect();
            json!({ "bands": bands, "least": found.stamp.least.centimes() })
        }
        "ibs" => json!({
            "production": text(found.ibs.production),
            "construction": text(found.ibs.construction),
            "tourism": text(found.ibs.tourism),
            "other": text(found.ibs.other),
            "reinvested": text(found.ibs.reinvested),
            "least": found.ibs.least.centimes(),
            "interest": text(found.ibs.interest),
            "anonymousSecurities": text(found.ibs.anonymous_securities),
            "management": text(found.ibs.management),
            "foreignServices": text(found.ibs.foreign_services),
            "instalment": text(found.ibs.instalment),
            "instalmentsDue": found.ibs.instalments_due,
        }),
        "ifu" => json!({
            "goods": text(found.ifu.goods),
            "services": text(found.ifu.services),
            "autoEntrepreneur": text(found.ifu.auto_entrepreneur),
            "least": found.ifu.least.centimes(),
            "leastAutoEntrepreneur": found.ifu.least_auto_entrepreneur.centimes(),
        }),
        "penalties" => {
            let insufficiency: Vec<Value> = found
                .penalties
                .insufficiency
                .iter()
                .map(|band| json!([band.above.centimes(), text(band.percent)]))
                .collect();
            json!({
                "latePayment": text(found.penalties.late_payment),
                "lateMonth": text(found.penalties.late_month),
                "lateMost": text(found.penalties.late_most),
                "lateReturnAndPayment": text(found.penalties.late_return_and_payment),
                "insufficiency": insufficiency,
            })
        }
        "casnos" => json!({
            "percent": text(found.casnos.percent),
            "leastBase": found.casnos.least_base.centimes(),
            "mostBase": found.casnos.most_base.centimes(),
        }),
        "irg" => {
            let brackets = found.irg.brackets.iter();
            let brackets: Vec<Value> = brackets
                .map(|bracket| json!([bracket.above.centimes(), text(bracket.percent)]))
                .collect();
            json!({
                "brackets": brackets,
                "jointFiling": text(found.irg.joint_filing),
                "rentLimit": found.irg.rent_limit.centimes(),
                "rentHome": text(found.irg.rent_home),
                "rentBusiness": text(found.irg.rent_business),
                "rentLand": text(found.irg.rent_land),
                "rentFarm": text(found.irg.rent_farm),
                "rentOverLimit": text(found.irg.rent_over_limit),
                "dividend": text(found.irg.dividend),
                "interest": text(found.irg.interest),
                "anonymousSecurities": text(found.irg.anonymous_securities),
                "savingsLimit": found.irg.savings_limit.centimes(),
                "savingsLow": text(found.irg.savings_low),
                "savingsHigh": text(found.irg.savings_high),
                "realEstateGain": text(found.irg.real_estate_gain),
                "mainHomeReduction": text(found.irg.main_home_reduction),
                "securitiesGain": text(found.irg.securities_gain),
                "securitiesGainReinvested": text(found.irg.securities_gain_reinvested),
            })
        }
        _ => panic!("unknown subject {of}"),
    })
}

fn irg(found: &MonthlyIrg) -> Value {
    json!({
        "cutBase": found.cut_base.centimes(),
        "scaleTax": text(found.scale_tax),
        "abatement": text(found.abatement),
        "afterRelief": four(found.after_relief),
        "afterReduction": four(found.after_reduction),
        "tax": found.tax.centimes(),
    })
}

fn scale(found: &IrgScale) -> Value {
    let abatement = |found: &Abatement| {
        json!({
            "percent": text(found.percent),
            "least": found.least.centimes(),
            "most": found.most.centimes(),
        })
    };
    let brackets: Vec<Value> = found
        .brackets
        .iter()
        .map(|bracket| json!([bracket.above.centimes(), text(bracket.percent)]))
        .collect();
    let fields = json!({
        "id": format!("{:?}", found.id),
        "brackets": brackets,
        "exemptUpTo": found.exempt_up_to.centimes(),
        "abatements": match &found.abatements {
            Abatements::Same(same) => abatement(same),
            Abatements::ByFamily { single, married } => {
                json!({ "single": abatement(single), "married": abatement(married) })
            }
            abatements => panic!("unknown abatements {abatements:?}"),
        },
        "reliefs": found.reliefs.iter().map(relief).collect::<Vec<_>>(),
    });
    row(fields, &found.validity, &found.law)
}

fn relief(relief: &Relief) -> Value {
    let statuses: Vec<&str> = relief
        .statuses
        .iter()
        .map(|status| match status {
            IrgStatus::Ordinary => "ordinary",
            IrgStatus::DisabledWorker => "disabled-worker",
            IrgStatus::GeneralSchemeRetiree => "general-scheme-retiree",
            status => panic!("unknown status {status:?}"),
        })
        .collect();
    let (name, rule) = match &relief.rule {
        ReliefRule::Exempt => ("exempt", json!(true)),
        ReliefRule::Share { percent, most } => (
            "share",
            json!({ "percent": text(*percent), "most": most.centimes() }),
        ),
        ReliefRule::Linear { times, less } => (
            "linear",
            json!({ "times": [times.0, times.1], "less": [less.0, less.1] }),
        ),
        rule => panic!("unknown rule {rule:?}"),
    };
    json!({
        "statuses": statuses,
        "from": relief.from.centimes(),
        "below": relief.below.centimes(),
        name: rule,
        "law": law(&relief.law),
    })
}

fn law(law: &LawRef) -> Value {
    json!({ "text": law.text, "article": law.article, "writtenBy": law.written_by })
}

fn row(fields: Value, validity: &Validity, written: &LawRef) -> Value {
    let Value::Object(mut fields) = fields else {
        panic!("not a row: {fields}");
    };
    let more = json!({
        "from": validity.from.to_string(),
        "to": validity.to.to_string(),
        "law": law(written),
    });
    fields.extend(more.as_object().cloned().unwrap());
    Value::Object(fields)
}

fn status(name: &str) -> IrgStatus {
    match name {
        "ordinary" => IrgStatus::Ordinary,
        "disabled-worker" => IrgStatus::DisabledWorker,
        "general-scheme-retiree" => IrgStatus::GeneralSchemeRetiree,
        _ => panic!("unknown status {name}"),
    }
}

fn scale_id(name: &str) -> ScaleId {
    match name {
        "From2003" => ScaleId::From2003,
        "From2005" => ScaleId::From2005,
        "From2008" => ScaleId::From2008,
        "From2010" => ScaleId::From2010,
        "FromJune2020" => ScaleId::FromJune2020,
        "From2021" => ScaleId::From2021,
        "From2022" => ScaleId::From2022,
        _ => panic!("unknown scale {name}"),
    }
}

fn branch(branch: Branch) -> &'static str {
    match branch {
        Branch::SocialInsurance => "social-insurance",
        Branch::WorkAccidents => "work-accidents",
        Branch::Pension => "pension",
        Branch::Unemployment => "unemployment",
        Branch::EarlyRetirement => "early-retirement",
        branch => panic!("unknown branch {branch:?}"),
    }
}

fn wilaya(wilaya: &SouthernWilaya) -> String {
    format!("{wilaya:?}")
}

fn sector(sector: &ExcludedSector) -> &'static str {
    match sector {
        ExcludedSector::Hydrocarbons => "hydrocarbons",
        ExcludedSector::Mines => "mines",
        sector => panic!("unknown sector {sector:?}"),
    }
}

fn day(value: &Value) -> Day {
    let parts: Vec<&str> = value.as_str().unwrap().split('-').collect();
    Day::new(
        parts[0].parse().unwrap(),
        parts[1].parse().unwrap(),
        parts[2].parse().unwrap(),
    )
    .unwrap()
}

fn text(value: Decimal) -> String {
    value.normalize().to_string()
}

/// A share of a dinar has no end: the vectors give four decimals of it.
fn four(value: Decimal) -> String {
    text(value.round_dp_with_strategy(4, RoundingStrategy::MidpointAwayFromZero))
}
