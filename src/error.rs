use core::fmt;

use crate::Day;

/// Why a rule could not be applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum JibayaError {
    /// No text was read for this year.
    UnknownYear(i16),
    /// No text was read for this day.
    UnknownDay(Day),
    /// An amount or a number that the rule does not take, with its name.
    InvalidInput(&'static str),
    /// A category that the text does not know.
    UnknownCategory,
}

impl JibayaError {
    /// The stable code, the same as in the npm package.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::UnknownYear(_) => "UNKNOWN_YEAR",
            Self::UnknownDay(_) => "UNKNOWN_DAY",
            Self::InvalidInput(_) => "INVALID_INPUT",
            Self::UnknownCategory => "UNKNOWN_CATEGORY",
        }
    }
}

impl fmt::Display for JibayaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownYear(year) => write!(f, "no text was read for the year {year}"),
            Self::UnknownDay(day) => write!(f, "no text was read for the day {day}"),
            Self::InvalidInput(name) => write!(f, "{name} is not valid"),
            Self::UnknownCategory => f.write_str("the category is not known"),
        }
    }
}

impl core::error::Error for JibayaError {}
