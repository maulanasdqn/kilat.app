use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::buyer_question::{
    BuyerQuestion, CommentedVideo, LookState, QuestionDraft, QuestionLook, QuestionTopic,
};
use super::port::Result;

#[derive(Debug, Clone, Copy)]
pub struct QuestionTask<'a> {
    pub workspace_id: Option<Uuid>,
    pub product: &'a str,
    pub question: Option<&'a str>,
    pub videos: &'a [CommentedVideo],
    pub known: &'a [String],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LookEnd {
    pub state: LookState,
    pub videos: usize,
}

impl From<LookState> for LookEnd {
    fn from(state: LookState) -> Self {
        Self { state, videos: 0 }
    }
}

#[async_trait]
pub trait CommentReader: Send + Sync {
    async fn read_comments(&self, topic: &QuestionTopic) -> Result<Vec<CommentedVideo>>;
    async fn list_open_comments(&self, links: &[String]) -> Result<Vec<String>>;
}

#[async_trait]
pub trait QuestionFinding: Send + Sync {
    async fn find_questions(&self, task: QuestionTask<'_>) -> Result<Vec<QuestionDraft>>;
}

#[async_trait]
pub trait QuestionRepository: Send + Sync {
    async fn try_start_look(&self, topic: &QuestionTopic, now: DateTime<Utc>) -> Result<bool>;
    async fn save_look(&self, topic: &QuestionTopic, end: LookEnd) -> Result<()>;
    async fn list_looks(&self, topics: &[QuestionTopic]) -> Result<Vec<QuestionLook>>;
    async fn save_questions(&self, questions: &[BuyerQuestion]) -> Result<()>;
    async fn list_questions(&self, topics: &[QuestionTopic]) -> Result<Vec<BuyerQuestion>>;
    async fn find_question(&self, id: Uuid) -> Result<Option<BuyerQuestion>>;
    async fn delete_questions(&self, ids: &[Uuid]) -> Result<()>;
    async fn save_visit(&self, workspace_id: Uuid) -> Result<()>;
    async fn has_visit(&self, workspace_id: Uuid) -> Result<bool>;
    async fn delete_old_questions(&self, before: DateTime<Utc>) -> Result<()>;
}
