use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::blog::BlogProblem;
use super::port::Result;
use super::post::{Post, PostState};
use super::post_place::{PostPlace, PostedPlace};
use super::post_plan::{OwnedPost, PostPlan};

pub const MAX_TRIES: i64 = 3;
pub const SEND_MINUTES: i64 = 5;
const LATEST_HOURS: i64 = 24;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct Delivery {
    pub tries: i64,
    pub next_at: Option<DateTime<Utc>>,
    pub is_running: bool,
    pub draft_id: Option<i64>,
    pub problem: Option<BlogProblem>,
    pub sent: Option<PostedPlace>,
}

#[async_trait]
pub trait DeliveryRepository: Send + Sync {
    async fn list_sendable(&self, now: DateTime<Utc>) -> Result<Vec<OwnedPost>>;
    async fn try_take_post(&self, post: &Post, taken: &Delivery) -> Result<bool>;
    async fn save_delivery(&self, post_id: Uuid, delivery: &Delivery) -> Result<()>;
    async fn save_sent(&self, post_id: Uuid, posted: &PostedPlace) -> Result<()>;
    async fn open_blog_plans(&self, workspace_id: Uuid, now: DateTime<Utc>) -> Result<()>;
    async fn close_blog_plans(&self, workspace_id: Uuid) -> Result<()>;
}

pub fn find_oldest_send(now: DateTime<Utc>) -> DateTime<Utc> {
    now - Duration::hours(LATEST_HOURS)
}

impl Delivery {
    #[must_use]
    pub fn build_new(&self) -> Self {
        Self {
            draft_id: self.draft_id,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn build_failed(&self, problem: BlogProblem, now: DateTime<Utc>) -> Self {
        let draft_id = self.draft_id.filter(|_| problem != BlogProblem::Gone);
        let can_wait = problem.can_wait() && self.tries < MAX_TRIES;
        let wait = Duration::minutes(SEND_MINUTES * self.tries.max(1));
        let end = if problem == BlogProblem::Gone {
            BlogProblem::Refused
        } else {
            problem
        };
        Self {
            tries: self.tries,
            next_at: can_wait.then(|| now + wait),
            is_running: false,
            draft_id,
            problem: (!can_wait).then_some(end),
            sent: None,
        }
    }

    #[must_use]
    pub fn build_taken(&self, now: DateTime<Utc>) -> Self {
        Self {
            tries: self.tries + 1,
            next_at: Some(now + Duration::minutes(SEND_MINUTES)),
            is_running: true,
            ..self.clone()
        }
    }

    pub fn is_taken(&self, now: DateTime<Utc>) -> bool {
        self.is_running && self.next_at.is_some_and(|next_at| next_at > now)
    }
}

impl PostPlan {
    pub fn list_hand_places(&self) -> Vec<PostPlace> {
        let mut places = self.places.clone();
        places.retain(|place| !self.auto_places.contains(place));
        places
    }
}

impl Post {
    pub fn list_hand_places(&self) -> Vec<PostPlace> {
        let plan = self.plan.as_ref();
        plan.map(PostPlan::list_hand_places).unwrap_or_default()
    }

    pub fn has_auto_place(&self) -> bool {
        let plan = self.plan.as_ref();
        plan.is_some_and(|plan| !plan.auto_places.is_empty())
    }

    pub fn find_send_problem(&self) -> Option<BlogProblem> {
        let delivery = self.delivery.as_ref().filter(|_| self.has_auto_place());
        delivery.and_then(|delivery| delivery.problem)
    }

    pub fn is_sending(&self, now: DateTime<Utc>) -> bool {
        let plan = self.plan.as_ref().filter(|_| self.has_auto_place());
        let is_time = plan.is_some_and(|plan| plan.goes_out_at <= now);
        let is_open = self.state == PostState::Ready && !self.has_open_claim() && !self.is_held();
        is_time && is_open && self.find_send_problem().is_none()
    }

    pub fn can_send(&self, now: DateTime<Utc>) -> bool {
        let next_at = self.delivery.as_ref().and_then(|row| row.next_at);
        self.is_sending(now) && next_at.is_none_or(|next_at| next_at <= now)
    }

    pub fn is_being_sent(&self, now: DateTime<Utc>) -> bool {
        let delivery = self.delivery.as_ref();
        delivery.is_some_and(|delivery| delivery.is_taken(now))
    }

    pub fn is_too_late(&self, now: DateTime<Utc>) -> bool {
        let plan = self.plan.as_ref();
        plan.is_some_and(|plan| plan.goes_out_at < find_oldest_send(now))
    }
}

#[cfg(test)]
#[path = "post_delivery_tests.rs"]
mod tests;
