use chrono::{DateTime, Days, NaiveDate, Utc};
use chrono_tz::Tz;
use serde::Deserialize;
use uuid::Uuid;

use super::error::DomainError;
use super::post::Post;
use super::post_plan::{
    build_local_time, find_moment, LocalTime, OldPlan, PostPlace, PostPlan, PostedPlace,
};

const LATE_DAY: &str = "This day is not here yet. Choose today or an earlier day.";
const OLD_DAY: &str = "This post did not exist on that day. Choose a later day.";
const AUTO_POST: &str = "kilat posted this. You cannot change the day.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PostedDay {
    Today,
    Yesterday,
    On { date: NaiveDate },
    NotYet,
}

impl PostPlan {
    pub fn build_old(&self) -> OldPlan {
        OldPlan {
            goes_out_at: self.goes_out_at,
            time_zone: self.time_zone.clone(),
            is_half_day: self.is_half_day,
        }
    }
}

impl PostedPlace {
    fn find_zone(&self) -> Tz {
        let zone = self.from_plan.as_ref().map(|plan| &plan.time_zone);
        zone.and_then(|zone| zone.parse().ok()).unwrap_or(Tz::UTC)
    }

    fn find_plan_moment(&self) -> Option<DateTime<Utc>> {
        self.from_plan.as_ref().map(|plan| plan.goes_out_at)
    }

    pub fn build_local(&self, now: DateTime<Utc>) -> LocalTime {
        build_local_time(self.posted_at, (self.find_zone(), now))
    }

    fn build_new_day(
        &self,
        date: NaiveDate,
        (created_at, now): (DateTime<Utc>, DateTime<Utc>),
    ) -> Result<Self, DomainError> {
        let build_error = |text: &str| Err(DomainError::InvalidInput(text.to_string()));
        let zone = self.find_zone();
        let find_local = |moment: DateTime<Utc>| moment.with_timezone(&zone).naive_local();
        if date > find_local(now).date() {
            return build_error(LATE_DAY);
        }
        if date < find_local(created_at).date() {
            return build_error(OLD_DAY);
        }
        let time = find_local(self.posted_at).time();
        let moment = find_moment(zone, (date, time));
        Ok(Self {
            posted_at: moment.max(created_at).min(now),
            marked_at: self.marked_at.or(Some(self.posted_at)),
            ..self.clone()
        })
    }
}

impl Post {
    pub fn list_round(&self) -> Vec<&PostedPlace> {
        let last = || self.posted.last()?.find_plan_moment();
        let plan = self.plan.as_ref();
        let moment = plan.map(|plan| plan.goes_out_at).or_else(last);
        let rows = self.posted.iter();
        rows.filter(|row| row.find_plan_moment() == moment)
            .collect()
    }

    #[must_use]
    pub fn build_planned(self, plan: PostPlan) -> Self {
        let old = self.plan.as_ref().map(|plan| plan.goes_out_at);
        let mut posted = self.posted.clone();
        for row in &mut posted {
            if old.is_some() && row.find_plan_moment() == old {
                row.from_plan = Some(plan.build_old());
            }
        }
        let is_same = old == Some(plan.goes_out_at);
        let post = if is_same {
            self
        } else {
            self.build_new_stock()
        };
        Self {
            plan: Some(plan),
            posted,
            ..post
        }
    }

    fn find_posted(&self, (place, moment): (PostPlace, DateTime<Utc>)) -> Option<usize> {
        let mut rows = self.posted.iter();
        rows.position(|row| row.place == place && row.posted_at == moment)
    }

    fn build_open_again(mut self, index: usize, person_id: Option<Uuid>) -> Self {
        let row = self.posted.remove(index);
        let old = row.from_plan.unwrap_or(OldPlan {
            goes_out_at: row.posted_at,
            time_zone: Tz::UTC.name().to_string(),
            is_half_day: false,
        });
        let mut plan = self.plan.take().unwrap_or(PostPlan {
            goes_out_at: old.goes_out_at,
            time_zone: old.time_zone,
            is_half_day: old.is_half_day,
            planned_by: person_id,
            ..PostPlan::default()
        });
        if !plan.places.contains(&row.place) {
            plan.places.push(row.place);
            plan.places.sort_unstable();
        }
        self.plan = Some(plan);
        self
    }

    pub fn build_corrected(
        mut self,
        (row, day): ((PostPlace, DateTime<Utc>), PostedDay),
        (person_id, now): (Option<Uuid>, DateTime<Utc>),
    ) -> Result<Self, DomainError> {
        let Some(index) = self.find_posted(row) else {
            return Ok(self);
        };
        let posted = &self.posted[index];
        if posted.is_auto {
            return Err(DomainError::InvalidInput(AUTO_POST.to_string()));
        }
        let today = now.with_timezone(&posted.find_zone()).date_naive();
        let date = match day {
            PostedDay::Today => today,
            PostedDay::Yesterday => today - Days::new(1),
            PostedDay::On { date } => date,
            PostedDay::NotYet => {
                let mut open = self.build_open_again(index, person_id);
                open.used_at = open.posted.iter().map(|row| row.posted_at).max();
                return Ok(open);
            }
        };
        if posted.build_local(now).date != date {
            self.posted[index] = posted.build_new_day(date, (self.created_at, now))?;
            self.used_at = self.posted.iter().map(|row| row.posted_at).max();
        }
        Ok(self)
    }
}

#[cfg(test)]
#[path = "post_round_tests.rs"]
mod tests;
