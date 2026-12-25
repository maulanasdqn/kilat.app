use chrono::{DateTime, Duration, Utc};

use super::post::{Post, PostState, PostWords};

pub const REVIEW_DAYS: i64 = 14;

impl Post {
    pub fn is_same_post(&self, words: &PostWords, image_key: Option<&str>) -> bool {
        self.words == *words && self.product.image_key.as_deref() == image_key
    }

    pub fn has_no_plan(&self, now: DateTime<Utc>) -> bool {
        let is_new = now - self.created_at < Duration::days(REVIEW_DAYS);
        let is_out = self.used_at.is_some() || !self.posted.is_empty();
        let is_own = self.moved.is_none();
        let has_words = !self.words.is_empty() && self.state != PostState::Failed;
        is_new && is_own && has_words && !is_out && self.plan.is_none()
    }
}

pub fn list_open_posts(posts: Vec<Post>, now: DateTime<Utc>) -> Vec<Post> {
    let mut open = posts;
    open.retain(|post| post.has_no_plan(now));
    open.sort_by_key(|post| post.created_at);
    open
}

#[cfg(test)]
#[path = "post_review_tests.rs"]
mod tests;
