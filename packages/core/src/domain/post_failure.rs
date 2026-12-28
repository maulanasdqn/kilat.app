use chrono::{DateTime, Duration, Utc};

use super::article::ARTICLE_MINUTES;
use super::post::{find_write_limit, Post, PostState};

pub const WRITE_FAILED: &str = "kilat could not write this. Your choice is saved. Try again.";
pub const CHANGE_FAILED: &str =
    "kilat could not make this change. Your words are the same. Try again.";

impl Post {
    pub fn is_late(&self, now: DateTime<Utc>) -> bool {
        let limit = if self.article.is_some() {
            now - Duration::minutes(ARTICLE_MINUTES)
        } else {
            find_write_limit(now)
        };
        self.state == PostState::Writing && self.started_at < limit
    }

    #[must_use]
    pub fn build_current(self, now: DateTime<Utc>) -> Self {
        let carousel = self.carousel.clone();
        let post = Self {
            carousel: carousel.map(|carousel| carousel.build_current(now)),
            ..self
        };
        if post.is_late(now) {
            return post.build_failed();
        }
        post
    }

    #[must_use]
    pub fn build_stock_question(self) -> Self {
        let title = &self.product.title;
        let problem = format!("{title} is sold out in your shop. Write about it anyway?");
        Self {
            state: PostState::Failed,
            problem: Some(problem),
            ..self
        }
    }

    #[must_use]
    pub fn build_failed(self) -> Self {
        let has_words = !self.words.is_empty();
        let (state, problem) = if has_words {
            (PostState::Ready, CHANGE_FAILED)
        } else {
            (PostState::Failed, WRITE_FAILED)
        };
        Self {
            state,
            problem: Some(problem.to_string()),
            ..self
        }
    }
}
