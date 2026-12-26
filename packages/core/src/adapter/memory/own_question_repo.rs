use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::lock;
use crate::domain::own_question::{OwnQuestionRepository, OwnTopic, MOST_OWN_TOPICS};
use crate::domain::port::Result;
use crate::domain::source_search::build_search_word;

#[derive(Default)]
pub struct MemoryOwnQuestionRepository {
    topics: Mutex<Vec<(Uuid, OwnTopic, DateTime<Utc>)>>,
    hidden: Mutex<Vec<(Uuid, String)>>,
}

#[async_trait]
impl OwnQuestionRepository for MemoryOwnQuestionRepository {
    async fn save_topic(&self, workspace_id: Uuid, topic: &OwnTopic) -> Result<()> {
        let mut rows = lock(&self.topics);
        rows.retain(|(owner, row, _)| (*owner, &row.topic) != (workspace_id, &topic.topic));
        rows.insert(0, (workspace_id, topic.clone(), Utc::now()));
        Ok(())
    }

    async fn list_topics(&self, workspace_id: Uuid) -> Result<Vec<OwnTopic>> {
        let rows = lock(&self.topics);
        let found = rows.iter().filter(|(owner, _, _)| *owner == workspace_id);
        let found = found.map(|(_, topic, _)| topic.clone());
        Ok(found.take(MOST_OWN_TOPICS).collect())
    }

    async fn delete_old_topics(&self, before: DateTime<Utc>) -> Result<()> {
        lock(&self.topics).retain(|(_, _, asked_at)| *asked_at >= before);
        Ok(())
    }

    async fn hide_text(&self, workspace_id: Uuid, text: &str) -> Result<()> {
        lock(&self.hidden).push((workspace_id, build_search_word(text)));
        Ok(())
    }

    async fn show_text(&self, workspace_id: Uuid, text: &str) -> Result<()> {
        let word = build_search_word(text);
        lock(&self.hidden).retain(|row| (row.0, &row.1) != (workspace_id, &word));
        Ok(())
    }

    async fn list_hidden(&self, workspace_id: Uuid) -> Result<Vec<String>> {
        let rows = lock(&self.hidden);
        let found = rows.iter().filter(|(owner, _)| *owner == workspace_id);
        Ok(found.map(|(_, word)| word.clone()).collect())
    }
}
