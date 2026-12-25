use std::collections::HashMap;

use chrono::{DateTime, Duration, NaiveDate, NaiveTime, Timelike, Utc};
use chrono_tz::Tz;
use serde::Deserialize;
use uuid::Uuid;

use super::post::Post;
use super::post_plan::{find_moment, FIRST_TIME};
use super::post_waiting::PostTask;

const LATE_HOURS: i64 = 24;
const QUIET_DAYS: i64 = 7;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
pub struct NewDay {
    pub id: Uuid,
    pub date: NaiveDate,
    pub time: String,
}

impl Post {
    pub fn is_day_over(&self, now: DateTime<Utc>) -> bool {
        let oldest = now - Duration::hours(LATE_HOURS);
        let plan = self.plan.as_ref();
        let is_old = plan.is_some_and(|plan| plan.goes_out_at < oldest);
        is_old && self.find_task(now) == Some(PostTask::Send)
    }

    pub fn build_late_key(&self) -> String {
        let moment = self.plan.as_ref().map(|plan| plan.goes_out_at.timestamp());
        format!("{}:{}", self.id, moment.unwrap_or_default())
    }
}

pub fn list_late_posts(posts: &[Post], now: DateTime<Utc>) -> Vec<Post> {
    let late = posts.iter().filter(|post| post.is_day_over(now));
    let mut late: Vec<Post> = late.cloned().collect();
    late.sort_by_key(|post| post.plan.as_ref().map(|plan| plan.goes_out_at));
    late
}

fn find_usual_time(zone: Tz, moments: &[DateTime<Utc>]) -> NaiveTime {
    let mut counts: HashMap<(u32, u32), (usize, DateTime<Utc>)> = HashMap::new();
    for moment in moments {
        let local = moment.with_timezone(&zone);
        let row = counts
            .entry((local.hour(), local.minute()))
            .or_insert((0, *moment));
        *row = (row.0 + 1, row.1.max(*moment));
    }
    let usual = counts.into_iter().max_by_key(|(_, count)| *count);
    let usual = usual.and_then(|((hour, minute), _)| NaiveTime::from_hms_opt(hour, minute, 0));
    usual.unwrap_or(FIRST_TIME)
}

pub fn list_new_moments(
    posts: &[Post],
    (zone, now): (Tz, DateTime<Utc>),
) -> Vec<(Post, DateTime<Utc>)> {
    let plans = posts.iter().filter_map(|post| post.plan.as_ref());
    let moments: Vec<DateTime<Utc>> = plans.map(|plan| plan.goes_out_at).collect();
    let time = find_usual_time(zone, &moments);
    let find_day = |moment: &DateTime<Utc>| moment.with_timezone(&zone).date_naive();
    let used: Vec<NaiveDate> = moments
        .iter()
        .filter(|moment| **moment > now)
        .map(find_day)
        .collect();
    let days = find_day(&now).iter_days().skip(1);
    let free = days.filter(|day| !used.contains(day));
    let free = free.map(|day| find_moment(zone, (day, time)));
    list_late_posts(posts, now).into_iter().zip(free).collect()
}

pub fn is_quiet_week(
    late: &[Post],
    (mailed_at, now): (Option<DateTime<Utc>>, DateTime<Utc>),
) -> bool {
    let plans = late.iter().filter_map(|post| post.plan.as_ref());
    let last_at = plans.map(|plan| plan.goes_out_at).max();
    let last_at = last_at.max(mailed_at);
    last_at.is_some_and(|last_at| last_at <= now - Duration::days(QUIET_DAYS))
}

#[cfg(test)]
#[path = "post_late_tests.rs"]
mod tests;
