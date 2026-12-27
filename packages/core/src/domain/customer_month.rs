use std::fmt;

use chrono::{DateTime, Datelike, Months, NaiveDate, NaiveTime, Utc};

use super::error::DomainError;
use super::port::Result;

const WRONG_MONTH: &str = "Write the month as 2026-11.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CustomerMonth(NaiveDate);

impl CustomerMonth {
    pub fn build(time: DateTime<Utc>) -> Self {
        let day = time.date_naive();
        Self(day.with_day(1).unwrap_or(day))
    }

    pub fn read(text: &str) -> Result<Self> {
        let day = NaiveDate::parse_from_str(&format!("{text}-01"), "%Y-%m-%d");
        let day = day.map_err(|_| DomainError::InvalidInput(WRONG_MONTH.to_string()))?;
        Ok(Self(day))
    }

    #[must_use]
    pub fn find_next(self) -> Self {
        Self(self.0 + Months::new(1))
    }

    #[must_use]
    pub fn find_previous(self) -> Self {
        Self(self.0 - Months::new(1))
    }

    pub fn get_span(self) -> (DateTime<Utc>, DateTime<Utc>) {
        let start = |month: Self| month.0.and_time(NaiveTime::MIN).and_utc();
        (start(self), start(self.find_next()))
    }
}

impl fmt::Display for CustomerMonth {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0.format("%Y-%m"))
    }
}

#[cfg(test)]
#[path = "customer_month_tests.rs"]
mod tests;
