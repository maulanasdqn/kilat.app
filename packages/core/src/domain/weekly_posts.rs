use async_trait::async_trait;
use chrono::{DateTime, Datelike, Days, NaiveDate, Timelike, Utc, Weekday};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::port::Result;
use super::post::Post;
use super::post_plan::PostPlace;
use super::week_idea::MOST_IDEAS;

pub const MOST_WEEKLY: usize = MOST_IDEAS;
pub const FIRST_WEEKLY: usize = 3;
pub const CLEAN_WANTED: usize = 10;
pub const FIRST_HOUR: u32 = 8;
const LAST_HOUR: u32 = 22;
const WEEK_DAYS: u64 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FewReason {
    Waiting,
    Credits,
    TrialOver,
    PlanOver,
    Ideas,
    Picture,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct WeeklyEnd {
    pub monday: NaiveDate,
    pub wanted: usize,
    pub made: usize,
    pub reason: Option<FewReason>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeeklyPosts {
    pub workspace_id: Uuid,
    pub person_id: Uuid,
    pub is_on: bool,
    pub count: usize,
    pub places: Vec<PostPlace>,
    pub next_monday: NaiveDate,
    #[serde(default)]
    pub last: Option<WeeklyEnd>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeeklyRoom {
    pub waiting: usize,
    pub left: usize,
    pub stop: FewReason,
    pub ideas: usize,
    pub few: FewReason,
}

#[async_trait]
pub trait WeeklyRepository: Send + Sync {
    async fn find_weekly(&self, workspace_id: Uuid) -> Result<Option<WeeklyPosts>>;
    async fn save_weekly(&self, weekly: &WeeklyPosts) -> Result<()>;
    async fn stop_weekly(&self, workspace_id: Uuid) -> Result<()>;
    async fn list_weekly(&self) -> Result<Vec<WeeklyPosts>>;
    async fn take_monday(&self, workspace_id: Uuid, monday: NaiveDate) -> Result<bool>;
    async fn restore_monday(&self, workspace_id: Uuid, monday: NaiveDate) -> Result<()>;
    async fn save_weekly_end(&self, workspace_id: Uuid, end: WeeklyEnd) -> Result<()>;
}

pub fn build_next_turn(monday: NaiveDate) -> NaiveDate {
    monday + Days::new(WEEK_DAYS)
}

pub fn find_next_monday(zone: Tz, now: DateTime<Utc>) -> NaiveDate {
    let local = now.with_timezone(&zone);
    let day = local.date_naive();
    let past = u64::from(day.weekday().num_days_from_monday());
    if past == 0 && local.hour() < FIRST_HOUR {
        return day;
    }
    day + Days::new(WEEK_DAYS - past)
}

pub fn count_clean_posts(posts: &[Post]) -> usize {
    let is_clean = |post: &&Post| {
        let is_approved = post.plan.is_some() || !post.posted.is_empty();
        let has_change = post.change_count > 0 || post.before.is_some();
        is_approved && !has_change && post.moved.is_none()
    };
    posts.iter().filter(is_clean).count()
}

impl FewReason {
    pub fn is_over(self) -> bool {
        matches!(self, Self::TrialOver | Self::PlanOver)
    }
}

impl WeeklyPosts {
    pub fn is_news(&self, end: &WeeklyEnd) -> bool {
        let is_same = |last: WeeklyEnd| last.made == 0 && last.reason == end.reason;
        end.made == 0 && !self.last.is_some_and(is_same)
    }

    pub fn find_turn(&self, zone: Tz, now: DateTime<Utc>) -> Option<NaiveDate> {
        let local = now.with_timezone(&zone);
        let day = local.date_naive();
        let is_open = (FIRST_HOUR..LAST_HOUR).contains(&local.hour());
        let is_turn = day.weekday() == Weekday::Mon && day >= self.next_monday;
        (self.is_on && is_open && is_turn).then_some(day)
    }

    pub fn build_end(&self, monday: NaiveDate, room: WeeklyRoom) -> WeeklyEnd {
        let open = self.count.saturating_sub(room.waiting);
        let made = open.min(room.left).min(room.ideas);
        let reason = if made == self.count {
            None
        } else if room.left == 0 && room.stop.is_over() {
            Some(room.stop)
        } else if made == open {
            Some(FewReason::Waiting)
        } else if made == room.left {
            Some(room.stop)
        } else {
            Some(room.few)
        };
        WeeklyEnd {
            monday,
            wanted: self.count,
            made,
            reason,
        }
    }
}

#[cfg(test)]
#[path = "weekly_posts_tests.rs"]
mod tests;
