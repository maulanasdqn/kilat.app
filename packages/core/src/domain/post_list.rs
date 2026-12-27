use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

use super::post::{Post, PostState};
use super::post_plan::PostPlace;

const MAX_WORDS: usize = 8;
const ROUND_DAYS: i64 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PostGroup {
    All,
    Ready,
    Planned,
    WentOut,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostSearch {
    pub words: Vec<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PostCounts {
    pub ready: usize,
    pub failed: usize,
    pub planned: usize,
    pub went_out: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct WentOut {
    pub at: DateTime<Utc>,
    pub places: Vec<PostPlace>,
}

impl PostSearch {
    pub fn parse(text: &str) -> Self {
        let text = text.to_lowercase();
        let words = text.split_whitespace().take(MAX_WORDS);
        Self {
            words: words.map(String::from).collect(),
        }
    }

    pub fn is_match(&self, post: &Post) -> bool {
        let words = &post.words;
        let parts = [
            &words.first_line,
            &words.text,
            &words.last_line,
            &post.product.title,
        ];
        let text = parts.map(|part| part.to_lowercase()).join(" ");
        self.words.iter().all(|word| text.contains(word))
    }
}

impl PostCounts {
    pub fn count_all(&self) -> usize {
        self.ready + self.failed + self.planned + self.went_out
    }

    pub fn find_first_group(&self) -> PostGroup {
        match (self.ready + self.failed, self.went_out, self.planned) {
            (0, 0, planned) if planned > 0 => PostGroup::Planned,
            (0, went_out, _) if went_out > 0 => PostGroup::WentOut,
            _ => PostGroup::Ready,
        }
    }

    pub fn count_group(&self, group: PostGroup) -> usize {
        match group {
            PostGroup::All => self.count_all(),
            PostGroup::Ready => self.ready + self.failed,
            PostGroup::Planned => self.planned,
            PostGroup::WentOut => self.went_out,
        }
    }
}

impl Post {
    pub fn find_group(&self) -> PostGroup {
        match (&self.plan, self.find_went_out()) {
            (Some(_), _) => PostGroup::Planned,
            (None, Some(_)) => PostGroup::WentOut,
            (None, None) => PostGroup::Ready,
        }
    }

    pub fn is_failed_draft(&self) -> bool {
        self.state == PostState::Failed && self.find_group() == PostGroup::Ready
    }

    pub fn find_went_out(&self) -> Option<WentOut> {
        let posted = self.posted.iter().map(|row| row.posted_at).max();
        let at = posted.or(self.used_at)?;
        let start = at - Duration::days(ROUND_DAYS);
        let round = self.posted.iter().filter(|row| row.posted_at > start);
        let mut places: Vec<PostPlace> = round.map(|row| row.place).collect();
        places.sort_unstable();
        places.dedup();
        Some(WentOut { at, places })
    }

    pub fn get_task_order(&self) -> u8 {
        match self.state {
            _ if self.is_stopped() || self.is_stock_back() => 0,
            PostState::Failed => 1,
            PostState::Writing => 2,
            PostState::Ready if self.used_at.is_none() => 3,
            PostState::Ready => 4,
        }
    }
}

#[cfg(test)]
#[path = "post_list_tests.rs"]
mod tests;
