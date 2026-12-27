use chrono::{DateTime, Utc};

use super::brand_profile::format_short_text;
use super::buyer_question::{is_same_text, BuyerQuestion};
use super::idea_sources::LONGEST_LINE;
use super::post::Post;
use super::product_angle::ANGLES;
use super::week_idea::{IdeaReason, IdeaSources, WeekIdea};

const START: &str = "subject";

impl BuyerQuestion {
    pub fn is_post(&self, post: &Post) -> bool {
        let text = post.theme.as_deref().filter(|_| post.question_id.is_some());
        text.is_some_and(|text| is_same_text(text, &self.text))
    }

    fn build_idea(&self) -> WeekIdea {
        let text = self.text.clone();
        WeekIdea {
            question_id: Some(self.id),
            ..WeekIdea::build(
                format!("question:{}", self.id),
                IdeaReason::Question { text },
            )
        }
    }
}

impl IdeaSources {
    pub(super) fn list_brand_angles(&self, now: DateTime<Utc>) -> Vec<WeekIdea> {
        let subject = self.subject.as_ref().map(|subject| &subject.title);
        let name = Some(&self.brand_name).filter(|name| !name.is_empty());
        let name = name.or(subject).filter(|_| self.products.is_empty());
        let Some(name) = name else {
            return Vec::new();
        };
        let line = format_short_text(name, LONGEST_LINE);
        let free = ANGLES.into_iter();
        let free = free.filter(|angle| self.is_angle_free((None, START), (*angle, now)));
        let ideas = free.map(|angle| {
            let line = line.clone();
            let is_told = self.is_told;
            let reason = IdeaReason::Subject {
                line,
                angle,
                is_told,
            };
            WeekIdea::build(angle.build_key(START), reason)
        });
        ideas.collect()
    }

    pub(super) fn list_question_ideas(&self) -> Vec<WeekIdea> {
        let is_open =
            |question: &&BuyerQuestion| !self.list_used().any(|post| question.is_post(post));
        let open = self.questions.iter().filter(is_open);
        open.map(BuyerQuestion::build_idea).collect()
    }
}

#[cfg(test)]
#[path = "brand_ideas_tests.rs"]
mod tests;
