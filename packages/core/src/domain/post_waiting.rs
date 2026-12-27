use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::account::MemberRole;
use super::post::{Post, PostState};
use super::post_plan::build_local_time;
use super::post_review::REVIEW_DAYS;
use super::post_yes::YesStep;
use super::team::TeamPerson;
use super::yes_rule::YesRule;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum PostTask {
    SoldOut,
    Stopped,
    Send,
    Check,
    Today,
    Yes,
    Change,
    Missed,
    Back,
    Write,
    Plan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingPost {
    pub task: PostTask,
    pub post: Post,
}

pub struct TaskReader<'a> {
    pub role: MemberRole,
    pub person_id: Option<Uuid>,
    pub people: &'a [TeamPerson],
    pub rule: YesRule,
}

impl TaskReader<'_> {
    fn can_answer(&self, post: &Post) -> bool {
        let person = post.find_answer_person(self.people);
        person.is_none_or(|person| match self.person_id {
            Some(id) => person.id == id,
            None => person.role == MemberRole::Owner,
        })
    }
}

impl PostTask {
    pub fn has_role(self) -> bool {
        matches!(self, Self::Yes | Self::Change)
    }
}

impl WaitingPost {
    pub fn is_for(&self, reader: &TaskReader) -> bool {
        match self.task {
            PostTask::Yes => reader.role == MemberRole::Owner && reader.rule != YesRule::Guest,
            PostTask::Change => reader.role == MemberRole::Editor || reader.can_answer(&self.post),
            _ => true,
        }
    }

    pub fn build_path(&self) -> String {
        match self.task {
            PostTask::SoldOut
            | PostTask::Stopped
            | PostTask::Send
            | PostTask::Today
            | PostTask::Missed => {
                format!("/publish/{}", self.post.id)
            }
            PostTask::Back => format!("/publish/{}/places", self.post.id),
            PostTask::Yes => "/publish/yes".to_string(),
            PostTask::Check if self.post.claims.is_empty() => {
                format!("/create/posts/{}/video", self.post.id)
            }
            _ => format!("/create/posts/{}", self.post.id),
        }
    }

    pub fn build_key(&self) -> String {
        format!("{:?}:{}", self.task, self.post.id).to_lowercase()
    }
}

impl Post {
    pub fn is_planned_today(&self, now: DateTime<Utc>) -> bool {
        self.plan.as_ref().is_some_and(|plan| {
            let today = build_local_time(now, (plan.find_zone(), now));
            plan.build_local(now).date == today.date
        })
    }

    fn find_plan_task(&self, now: DateTime<Utc>) -> Option<PostTask> {
        if self.is_stock_stopped() {
            return Some(PostTask::SoldOut);
        }
        if self.has_open_claim() {
            return Some(PostTask::Check);
        }
        if self.is_missed(now) {
            return Some(PostTask::Missed);
        }
        match self.find_yes_step() {
            YesStep::Waits => return Some(PostTask::Yes),
            YesStep::Change => return Some(PostTask::Change),
            YesStep::Free | YesStep::Given => {}
        }
        if self.find_send_problem().is_some() {
            return Some(PostTask::Stopped);
        }
        if self.is_due(now) {
            return Some(PostTask::Send);
        }
        let has_turn = self.is_planned_today(now) && !self.list_hand_places().is_empty();
        has_turn.then_some(PostTask::Today)
    }

    pub fn find_task(&self, now: DateTime<Utc>) -> Option<PostTask> {
        let is_new = now - self.created_at < Duration::days(REVIEW_DAYS);
        match self.state {
            PostState::Writing => None,
            PostState::Failed => is_new.then_some(PostTask::Write),
            PostState::Ready if self.plan.is_some() => self.find_plan_task(now),
            PostState::Ready if self.is_stock_back() => Some(PostTask::Back),
            PostState::Ready => self.is_plan_missing(now).then_some(PostTask::Plan),
        }
    }
}

pub fn list_waiting_posts(posts: Vec<Post>, now: DateTime<Utc>) -> Vec<WaitingPost> {
    let find_row = |post: Post| post.find_task(now).map(|task| WaitingPost { task, post });
    let mut rows: Vec<WaitingPost> = posts.into_iter().filter_map(find_row).collect();
    rows.sort_by_key(|row| {
        let moment = row.post.plan.as_ref().map(|plan| plan.goes_out_at);
        (
            !matches!(row.task, PostTask::SoldOut | PostTask::Stopped),
            moment.is_none(),
            moment,
            row.task,
            row.post.created_at,
        )
    });
    rows
}

#[cfg(test)]
#[path = "post_waiting_tests.rs"]
mod tests;
