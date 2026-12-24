use chrono::{DateTime, Days, Duration, NaiveDate, NaiveTime, TimeZone, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::error::DomainError;
use super::post::Post;

const FIRST_TIME: NaiveTime = NaiveTime::from_hms_opt(18, 0, 0).expect("18:00 is a time");
const TIME_FORMAT: &str = "%H:%M";
const HALF_DAY_FORMAT: &str = "%-I:%M %p";
const LONGEST_DAYS: i64 = 366;
const LONGEST_JUMP: i64 = 3;
const BAD_ZONE: &str = "kilat does not know this time zone.";
const BAD_TIME: &str = "Write the time as 18:00.";
const OLD_TIME: &str = "This time is over. Choose a later time.";
const FAR_TIME: &str = "Choose a day in the next 12 months.";

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum PostPlace {
    Instagram,
    Facebook,
    Tiktok,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PostPlan {
    pub places: Vec<PostPlace>,
    pub goes_out_at: DateTime<Utc>,
    pub time_zone: String,
    #[serde(default)]
    pub planned_by: Option<Uuid>,
    #[serde(default)]
    pub can_remind: bool,
    #[serde(default)]
    pub is_half_day: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PostedPlace {
    pub place: PostPlace,
    pub posted_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PlanTime {
    Next,
    Hour,
    Tomorrow,
    At { date: NaiveDate, time: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct LocalTime {
    pub date: NaiveDate,
    pub day: String,
    pub time: String,
    pub zone_name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OwnedPost {
    pub workspace_id: Uuid,
    #[serde(flatten)]
    pub post: Post,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanTurn {
    Remind,
    ReadPrice,
}

impl PostPlace {
    pub fn get_name(self) -> &'static str {
        match self {
            Self::Instagram => "Instagram",
            Self::Facebook => "Facebook",
            Self::Tiktok => "TikTok",
        }
    }
}

pub fn parse_zone(name: &str) -> Result<Tz, DomainError> {
    name.parse()
        .map_err(|_| DomainError::InvalidInput(BAD_ZONE.to_string()))
}

pub fn find_moment(zone: Tz, (date, time): (NaiveDate, NaiveTime)) -> DateTime<Utc> {
    let local = date.and_time(time);
    let mut moments =
        (0..=LONGEST_JUMP).map(|hours| zone.from_local_datetime(&(local + Duration::hours(hours))));
    let found = moments.find_map(chrono::LocalResult::earliest);
    found.map_or_else(|| local.and_utc(), |moment| moment.with_timezone(&Utc))
}

fn format_day(date: NaiveDate, today: NaiveDate) -> String {
    match (date - today).num_days() {
        0 => "today".to_string(),
        1 => "tomorrow".to_string(),
        -1 => "yesterday".to_string(),
        2..=6 => date.format("%A").to_string(),
        _ => date.format("%B %-d").to_string(),
    }
}

pub fn build_local_time(moment: DateTime<Utc>, (zone, now): (Tz, DateTime<Utc>)) -> LocalTime {
    let local = moment.with_timezone(&zone);
    let name = zone.name();
    let city = name.rsplit('/').next().unwrap_or(name);
    let date = local.date_naive();
    LocalTime {
        date,
        day: format_day(date, now.with_timezone(&zone).date_naive()),
        time: local.format(TIME_FORMAT).to_string(),
        zone_name: city.replace('_', " "),
    }
}

fn find_free_moment(zone: Tz, now: DateTime<Utc>, planned: &[DateTime<Utc>]) -> DateTime<Utc> {
    let build_local = |moment: &DateTime<Utc>| moment.with_timezone(&zone).naive_local();
    let time = planned
        .iter()
        .max()
        .map_or(FIRST_TIME, |last| build_local(last).time());
    let used: Vec<NaiveDate> = planned
        .iter()
        .map(|moment| build_local(moment).date())
        .collect();
    let mut day = build_local(&now).date() + Days::new(1);
    while used.contains(&day) {
        day = day + Days::new(1);
    }
    find_moment(zone, (day, time))
}

pub fn find_plan_moment(
    time: &PlanTime,
    (zone, now): (Tz, DateTime<Utc>),
    planned: &[DateTime<Utc>],
) -> Result<DateTime<Utc>, DomainError> {
    let build_error = |text: &str| DomainError::InvalidInput(text.to_string());
    let moment = match time {
        PlanTime::Next => find_free_moment(zone, now, planned),
        PlanTime::Hour => now + Duration::hours(1),
        PlanTime::Tomorrow => now + Duration::days(1),
        PlanTime::At { date, time } => {
            let time = NaiveTime::parse_from_str(time, TIME_FORMAT);
            find_moment(zone, (*date, time.map_err(|_| build_error(BAD_TIME))?))
        }
    };
    if moment <= now {
        return Err(build_error(OLD_TIME));
    }
    if moment > now + Duration::days(LONGEST_DAYS) {
        return Err(build_error(FAR_TIME));
    }
    Ok(moment)
}

impl PostPlan {
    pub fn find_zone(&self) -> Tz {
        self.time_zone.parse().unwrap_or(Tz::UTC)
    }

    pub fn build_local(&self, now: DateTime<Utc>) -> LocalTime {
        build_local_time(self.goes_out_at, (self.find_zone(), now))
    }

    pub fn format_clock(&self) -> String {
        let local = self.goes_out_at.with_timezone(&self.find_zone());
        let format = if self.is_half_day {
            HALF_DAY_FORMAT
        } else {
            TIME_FORMAT
        };
        local.format(format).to_string()
    }

    #[must_use]
    pub fn build_moved(self, zone: Tz) -> Self {
        let local = self.goes_out_at.with_timezone(&self.find_zone());
        let local = local.naive_local();
        Self {
            goes_out_at: find_moment(zone, (local.date(), local.time())),
            time_zone: zone.name().to_string(),
            ..self
        }
    }
}

#[cfg(test)]
#[path = "post_plan_tests.rs"]
mod tests;
