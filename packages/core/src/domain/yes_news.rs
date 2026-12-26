use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;
use uuid::Uuid;

use super::port::Result;
use super::post::Post;
use super::post_plan::OwnedPost;
use super::post_yes::YesStep;

const QUIET_MINUTES: i64 = 10;
const LONGEST_MINUTES: i64 = 60;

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
    async fn save_answer(&self, post: &Post, old: YesStep) -> Result<bool>;
}

impl YesNews {
    fn build_key(&self) -> NewsKey {
        let post = &self.owned.post;
        let step = post.find_yes_step();
        NewsKey {
            workspace_id: self.owned.workspace_id,
            step,
            person_id: post.find_maker_id().filter(|_| step != YesStep::Waits),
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
#[path = "yes_news_tests.rs"]
mod tests;
