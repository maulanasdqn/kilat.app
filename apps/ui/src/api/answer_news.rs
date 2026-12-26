use serde::Deserialize;

use crate::api::post_types::Post;
use crate::api::yes_calls::AskedPost;
use crate::api::yes_calls::YesStep;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct FoundAnswer {
    pub asked: AskedPost,
    pub person: Option<String>,
    pub is_own: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PastStep {
    Changes,
    Given,
    Over,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PastAnswer {
    pub row: AskedPost,
    pub step: PastStep,
    pub person: Option<String>,
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AnswerNews {
    Words(Box<Post>),
    Past(Box<PastAnswer>),
}

impl AnswerNews {
    #[must_use]
    pub fn build_with_note(self, text: &str) -> Self {
        match self {
            Self::Past(past) => Self::Past(Box::new(PastAnswer {
                note: Some(text.trim().to_string()),
                ..*past
            })),
            Self::Words(post) => Self::Words(post),
        }
    }
}

impl FoundAnswer {
    pub fn build_own(row: &AskedPost, post: Post) -> Self {
        let person = post.find_guest().map(String::from);
        Self {
            is_own: person.is_none(),
            person,
            asked: row.build_with(post),
        }
    }

    fn find_step(&self) -> Option<PastStep> {
        let post = &self.asked.post;
        match post.yes_step {
            YesStep::Waits | YesStep::Change if post.send.is_missed => Some(PastStep::Over),
            YesStep::Change if !self.is_own => Some(PastStep::Changes),
            YesStep::Given if !self.is_own => Some(PastStep::Given),
            _ => None,
        }
    }

    pub fn find_news(self, old: &Post) -> Option<AnswerNews> {
        let Some(step) = self.find_step() else {
            let post = self.asked.post;
            let is_new = post.yes_step == YesStep::Waits && post.yes_key != old.yes_key;
            return is_new.then(|| AnswerNews::Words(Box::new(post)));
        };
        Some(AnswerNews::Past(Box::new(PastAnswer {
            row: self.asked,
            step,
            person: self.person,
            note: None,
        })))
    }
}

#[cfg(test)]
#[path = "answer_news_tests.rs"]
mod tests;
