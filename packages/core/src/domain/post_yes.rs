use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::brand_profile::format_long_text;
use super::error::DomainError;
use super::post::Post;
use super::post_plan::{PostPlace, PostPlan};

const LONGEST_WISH: usize = 300;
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
    pub changed_by: Option<Uuid>,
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

pub fn read_wish(text: &str) -> Result<String, DomainError> {
    let text = format_long_text(text, LONGEST_WISH);
    if text.trim().is_empty() {
        return Err(DomainError::InvalidInput(EMPTY_WISH.to_string()));
    }
    Ok(text)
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

    pub fn find_maker_id(&self) -> Option<Uuid> {
        let plan = self.plan.as_ref()?;
        let changer = plan.yes.as_ref().and_then(|yes| yes.changed_by);
        changer.or(plan.planned_by)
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

    pub fn validate_yes(&self) -> Result<(), DomainError> {
        if self.is_held() {
            return Err(DomainError::AlreadyExists(YES_FIRST.to_string()));
        }
        Ok(())
    }

    fn find_changer(&self) -> Option<Uuid> {
        self.plan.as_ref()?.yes.as_ref()?.changed_by
    }

    fn build_with_yes(self, yes: Option<PlanYes>) -> Self {
        let plan = self.plan.map(|plan| PostPlan { yes, ..plan });
        Self { plan, ..self }
    }

    #[must_use]
    pub fn build_given(self, by: Option<String>) -> Self {
        let given = self.plan.as_ref().map(|plan| self.build_seen(plan));
        let yes = PlanYes {
            given,
            wish: None,
            by,
            changed_by: self.find_changer(),
        };
        self.build_with_yes(Some(yes))
    }

    pub fn build_with_wish(self, text: &str, by: Option<String>) -> Result<Self, DomainError> {
        let text = read_wish(text)?;
        let seen = self.plan.as_ref().map(|plan| self.build_seen(plan));
        let wish = seen.map(|seen| YesWish { text, seen });
        let yes = PlanYes {
            given: None,
            wish,
            by,
            changed_by: self.find_changer(),
        };
        Ok(self.build_with_yes(Some(yes)))
    }

    #[must_use]
    pub fn build_free(self) -> Self {
        self.build_with_yes(None)
    }

    #[must_use]
    pub fn build_asked(self) -> Self {
        let yes = PlanYes {
            changed_by: self.find_changer(),
            ..PlanYes::default()
        };
        self.build_with_yes(Some(yes))
    }

    #[must_use]
    pub fn build_for_owner(self) -> Self {
        match self.find_yes_step() {
            YesStep::Given => self.build_free(),
            _ => self,
        }
    }

    #[must_use]
    pub fn build_for_editor(self, person_id: Option<Uuid>) -> Self {
        let post = match self.find_yes_step() {
            YesStep::Free if self.plan.is_some() => self.build_given(None),
            _ => self,
        };
        post.build_with_changer(person_id)
    }

    #[must_use]
    pub fn build_with_changer(mut self, person_id: Option<Uuid>) -> Self {
        let yes = self.plan.as_mut().and_then(|plan| plan.yes.as_mut());
        if let Some(yes) = yes {
            yes.changed_by = person_id;
        }
        self
    }
}

#[cfg(test)]
#[path = "post_yes_tests.rs"]
pub mod tests;
