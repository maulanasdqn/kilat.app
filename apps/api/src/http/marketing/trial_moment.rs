use chrono::{DateTime, Duration, Utc};
use kilat_core::application::trial_mail::{FIRST_HOURS, LAST_HOURS};
use kilat_core::domain::credit::{CreditRules, OwnedPeriod};

const START_HOURS: i64 = 24;
const START_SPAN: i64 = 4;
const END_SPAN: i64 = 48;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrialMoment {
    FirstDay,
    BeforeEnd,
    AfterEnd,
}

impl TrialMoment {
    pub const ALL: [Self; 3] = [Self::FirstDay, Self::BeforeEnd, Self::AfterEnd];

    pub fn build_key(self, row: &OwnedPeriod) -> String {
        let name = match self {
            Self::FirstDay => "first-mail",
            Self::BeforeEnd => "trial-mail",
            Self::AfterEnd => "end-mail",
        };
        format!("{name}:{}", row.period.id)
    }

    pub fn build_span(
        self,
        rules: &CreditRules,
        now: DateTime<Utc>,
    ) -> (DateTime<Utc>, DateTime<Utc>) {
        let hours = match self {
            Self::FirstDay => {
                let until = rules.trial_days * 24 - START_HOURS;
                (until - START_SPAN, until)
            }
            Self::BeforeEnd => (LAST_HOURS, FIRST_HOURS),
            Self::AfterEnd => (-END_SPAN, 0),
        };
        (
            now + Duration::hours(hours.0),
            now + Duration::hours(hours.1),
        )
    }

    pub fn has_right_posts(self, count: usize) -> bool {
        match self {
            Self::FirstDay => count == 0,
            Self::BeforeEnd => true,
            Self::AfterEnd => count > 0,
        }
    }

    pub fn must_wait_morning(self) -> bool {
        self != Self::FirstDay
    }
}

#[cfg(test)]
#[path = "trial_moment_tests.rs"]
mod tests;
