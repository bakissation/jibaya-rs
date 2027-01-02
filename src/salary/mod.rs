//! What the law fixes about a salary, by date.
//!
//! Every table has the days it is in force. A day that no text read covers is an error, never the nearest row:
//! see [`JibayaError::UnknownDay`](crate::JibayaError::UnknownDay).
//!
//! A caller reads the rows and never builds one. Each names its article, and so does each relief.
//!
//! The next law may add a case to an enum or a part to a result: both are `#[non_exhaustive]`. A case that a caller does
//! not know must be an error there, never an amount.

mod arrears;
mod contributions;
pub(crate) mod irg;
pub(crate) mod law;
mod leave;
mod minimum_wage;
mod scales;
mod seizure;
mod sickness;
mod training;

pub use arrears::{ArrearsIrg, arrears_irg, arrears_months};
pub use contributions::{
    Branch, BuildingShares, CnasBranch, CnasRates, CnasShares, building_shares, cnas, cnas_rates,
};
pub use irg::{IrgCase, MonthlyIrg, OccasionalWork, monthly_irg, non_monthly_irg, occasional_irg};
pub use law::{LawRef, Validity};
pub use leave::{LeaveRules, leave_rules};
pub use minimum_wage::{MinimumWage, minimum_wage};
pub use scales::{
    Abatement, Abatements, Bracket, ExcludedSector, IrgScale, IrgStatus, Relief, ReliefRule,
    ScaleId, SouthernReduction, SouthernWilaya, irg_scale, irg_scale_by_id, southern_reduction,
};
pub use seizure::{Debt, Seizable, seizable};
pub use sickness::{MaternityLeave, Sickness, maternity_leave, sick_benefit, sick_note_days};
pub use training::{HalfYear, TrainingTaxes, training_taxes};
