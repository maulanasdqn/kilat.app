use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::lock;
use crate::domain::buyer_question::{BuyerQuestion, LookState, QuestionLook, QuestionTopic};
use crate::domain::port::Result;
use crate::domain::question_port::{LookEnd, QuestionRepository};

#[derive(Default)]
pub struct MemoryQuestionRepository {
    looks: Mutex<Vec<QuestionLook>>,
    questions: Mutex<Vec<BuyerQuestion>>,
    visits: Mutex<Vec<Uuid>>,
}

#[async_trait]
impl QuestionRepository for MemoryQuestionRepository {
    async fn try_start_look(&self, topic: &QuestionTopic, now: DateTime<Utc>) -> Result<bool> {
        let mut looks = lock(&self.looks);
        let old = looks.iter().find(|look| look.topic == *topic);
        if old.is_some_and(|look| !look.is_due(now)) {
            return Ok(false);
        }
        looks.retain(|look| look.topic != *topic);
        looks.push(QuestionLook {
            topic: topic.clone(),
            state: LookState::Running,
            started_at: now,
            videos: 0,
        });
        Ok(true)
    }

    async fn save_look(&self, topic: &QuestionTopic, end: LookEnd) -> Result<()> {
        let mut looks = lock(&self.looks);
        let found = looks.iter_mut().find(|look| look.topic == *topic);
        if let Some(look) = found {
            look.state = end.state;
            look.videos = end.videos;
        }
        Ok(())
    }

    async fn list_looks(&self, topics: &[QuestionTopic]) -> Result<Vec<QuestionLook>> {
        let looks = lock(&self.looks);
        let found = looks.iter().filter(|look| topics.contains(&look.topic));
        Ok(found.cloned().collect())
    }

    async fn save_questions(&self, questions: &[BuyerQuestion]) -> Result<()> {
        let mut rows = lock(&self.questions);
        rows.retain(|row| questions.iter().all(|question| question.id != row.id));
        rows.extend(questions.iter().cloned());
        Ok(())
    }

    async fn list_questions(&self, topics: &[QuestionTopic]) -> Result<Vec<BuyerQuestion>> {
        let rows = lock(&self.questions);
        let found = rows.iter().filter(|row| topics.contains(&row.topic));
        Ok(found.cloned().collect())
    }

    async fn find_question(&self, id: Uuid) -> Result<Option<BuyerQuestion>> {
        let rows = lock(&self.questions);
        Ok(rows.iter().find(|row| row.id == id).cloned())
    }

    async fn delete_questions(&self, ids: &[Uuid]) -> Result<()> {
        lock(&self.questions).retain(|row| !ids.contains(&row.id));
        Ok(())
    }

    async fn save_visit(&self, workspace_id: Uuid) -> Result<()> {
        lock(&self.visits).push(workspace_id);
        Ok(())
    }

    async fn has_visit(&self, workspace_id: Uuid) -> Result<bool> {
        Ok(lock(&self.visits).contains(&workspace_id))
    }

    async fn delete_old_questions(&self, before: DateTime<Utc>) -> Result<()> {
        lock(&self.questions).retain(|row| row.seen_at >= before);
        Ok(())
    }
}
