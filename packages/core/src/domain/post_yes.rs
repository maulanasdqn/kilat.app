use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::brand_profile::format_long_text;
use super::error::DomainError;
use super::port::Result;
use super::post::Post;
use super::post_plan::{OwnedPost, PostPlace, PostPlan};

const LONGEST_WISH: usize = 300;
const QUIET_MINUTES: i64 = 10;
const LONGEST_MINUTES: i64 = 60;
const EMPTY_WISH: &str = "Write what you want to be different.";
const YES_FIRST: &str = "The owner did not say yes to this post yet.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct SeenPost {
    pub key: Uuid,
    pub places: Vec<PostPlace>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct YesWish {
    pub text: String,
    pub seen: SeenPost,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct PlanYes {
    pub given: Option<SeenPost>,
    pub wish: Option<YesWish>,
    pub by: Option<String>,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum YesStep {
    Free,
    Waits,
    Change,
    Given,
}

#[derive(Debug, Clone, Deserialize)]
pub struct YesNews {
    #[serde(flatten)]
    pub owned: OwnedPost,
    pub yes_step_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NewsKey {
    pub workspace_id: Uuid,
    pub step: YesStep,
    pub person_id: Option<Uuid>,
}

#[async_trait]
pub trait YesRepository: Send + Sync {
    async fn list_yes_news(&self) -> Result<Vec<YesNews>>;
    async fn take_yes_news(&self, news: &YesNews) -> Result<bool>;
}

impl Post {
    pub fn build_yes_key(&self) -> Uuid {
        let cards = self.carousel.as_ref().filter(|carousel| carousel.is_used);
        let parts = serde_json::json!([
            self.words,
            self.place_words,
            self.product.image_key,
            self.video.sentences,
            cards.map(|carousel| &carousel.cards),
        ]);
        Uuid::new_v5(&self.id, parts.to_string().as_bytes())
    }

    fn build_seen(&self, plan: &PostPlan) -> SeenPost {
        SeenPost {
            key: self.build_yes_key(),
            places: plan.places.clone(),
        }
    }

    fn is_seen(&self, plan: &PostPlan, seen: &SeenPost) -> bool {
        let mut places = plan.places.iter();
        places.all(|place| seen.places.contains(place)) && seen.key == self.build_yes_key()
    }

    pub fn find_yes_step(&self) -> YesStep {
        let Some(plan) = &self.plan else {
            return YesStep::Free;
        };
        let Some(yes) = &plan.yes else {
            return YesStep::Free;
        };
        let is_seen = |seen: &SeenPost| self.is_seen(plan, seen);
        if yes.given.as_ref().is_some_and(is_seen) {
            return YesStep::Given;
        }
        if yes.wish.as_ref().is_some_and(|wish| is_seen(&wish.seen)) {
            return YesStep::Change;
        }
        YesStep::Waits
    }

    pub fn find_yes_guest(&self) -> Option<&str> {
        self.plan.as_ref()?.yes.as_ref()?.by.as_deref()
    }

    pub fn is_plan_over(&self, now: DateTime<Utc>) -> bool {
        let plan = self.plan.as_ref();
        plan.is_some_and(|plan| plan.goes_out_at <= now)
    }

    pub fn is_held(&self) -> bool {
        matches!(self.find_yes_step(), YesStep::Waits | YesStep::Change)
    }

    pub fn is_missed(&self, now: DateTime<Utc>) -> bool {
        self.is_held() && self.is_plan_over(now)
    }

    pub fn is_asked(&self, now: DateTime<Utc>) -> bool {
        let is_open = !self.is_plan_over(now) && !self.has_open_claim();
        is_open && self.find_yes_step() == YesStep::Waits
    }

    pub fn validate_yes(&self) -> std::result::Result<(), DomainError> {
        if self.is_held() {
            return Err(DomainError::AlreadyExists(YES_FIRST.to_string()));
        }
        Ok(())
    }

    fn build_with_yes(self, yes: Option<PlanYes>) -> Self {
        let plan = self.plan.map(|plan| PostPlan { yes, ..plan });
        Self { plan, ..self }
    }

    #[must_use]
    pub fn build_given(self, by: Option<String>) -> Self {
        let given = self.plan.as_ref().map(|plan| self.build_seen(plan));
        let wish = None;
        self.build_with_yes(Some(PlanYes { given, wish, by }))
    }

    pub fn build_with_wish(
        self,
        text: &str,
        by: Option<String>,
    ) -> std::result::Result<Self, DomainError> {
        let text = format_long_text(text, LONGEST_WISH);
        if text.trim().is_empty() {
            return Err(DomainError::InvalidInput(EMPTY_WISH.to_string()));
        }
        let seen = self.plan.as_ref().map(|plan| self.build_seen(plan));
        let wish = seen.map(|seen| YesWish { text, seen });
        let given = None;
        Ok(self.build_with_yes(Some(PlanYes { given, wish, by })))
    }

    #[must_use]
    pub fn build_free(self) -> Self {
        self.build_with_yes(None)
    }

    #[must_use]
    pub fn build_asked(self) -> Self {
        self.build_with_yes(Some(PlanYes::default()))
    }

    #[must_use]
    pub fn build_for_owner(self) -> Self {
        match self.find_yes_step() {
            YesStep::Given => self.build_free(),
            _ => self,
        }
    }

    #[must_use]
    pub fn build_for_editor(self) -> Self {
        match self.find_yes_step() {
            YesStep::Free if self.plan.is_some() => self.build_given(None),
            _ => self,
        }
    }
}

impl YesNews {
    fn build_key(&self) -> NewsKey {
        let post = &self.owned.post;
        let step = post.find_yes_step();
        let planner = post.plan.as_ref().and_then(|plan| plan.planned_by);
        NewsKey {
            workspace_id: self.owned.workspace_id,
            step,
            person_id: planner.filter(|_| step != YesStep::Waits),
        }
    }
}

pub fn list_ready_news(rows: Vec<YesNews>, now: DateTime<Utc>) -> BTreeMap<NewsKey, Vec<YesNews>> {
    let mut letters: BTreeMap<NewsKey, Vec<YesNews>> = BTreeMap::new();
    for row in rows {
        let is_over = row.owned.post.is_plan_over(now);
        if !is_over && row.owned.post.find_yes_step() != YesStep::Free {
            letters.entry(row.build_key()).or_default().push(row);
        }
    }
    let is_past = |moment: Option<DateTime<Utc>>, minutes| {
        moment.is_some_and(|moment| moment <= now - Duration::minutes(minutes))
    };
    letters.retain(|_, rows| {
        let moments = || rows.iter().map(|row| row.yes_step_at);
        is_past(moments().max(), QUIET_MINUTES) || is_past(moments().min(), LONGEST_MINUTES)
    });
    letters
}

#[cfg(test)]
#[path = "post_yes_tests.rs"]
mod tests;
