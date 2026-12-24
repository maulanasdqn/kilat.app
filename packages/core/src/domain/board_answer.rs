use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::error::DomainError;

const MAX_COMMENT: usize = 500;
const MAX_NAME: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum AnswerKind {
    Like,
    Comment,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct BoardAnswer {
    pub id: String,
    pub bookmark_id: Uuid,
    #[serde(skip_serializing)]
    pub visitor_id: Uuid,
    pub kind: AnswerKind,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AnswerDraft {
    pub folder_id: Uuid,
    pub bookmark_id: Uuid,
    pub visitor_id: Uuid,
    pub kind: AnswerKind,
    pub name: Option<String>,
    pub text: Option<String>,
}

#[derive(Debug, Clone, Deserialize, utoipa::ToSchema)]
pub struct CommentDraft {
    pub bookmark_id: Uuid,
    pub visitor_id: Uuid,
    #[serde(default)]
    pub name: String,
    pub text: String,
}

fn validate_length(label: &str, text: &str, limit: usize) -> Result<(), DomainError> {
    let length = text.chars().count();
    if length <= limit {
        return Ok(());
    }
    Err(DomainError::InvalidInput(format!(
        "The {label} has {length} characters. Use {limit} or fewer."
    )))
}

pub fn validate_comment(draft: &CommentDraft) -> Result<CommentDraft, DomainError> {
    let name = draft.name.trim();
    let text = draft.text.trim();
    if text.is_empty() {
        return Err(DomainError::InvalidInput(
            "The comment is empty. Write what you think of this idea.".to_string(),
        ));
    }
    validate_length("name", name, MAX_NAME)?;
    validate_length("comment", text, MAX_COMMENT)?;
    Ok(CommentDraft {
        name: name.to_string(),
        text: text.to_string(),
        ..draft.clone()
    })
}

#[cfg(test)]
#[path = "board_answer_tests.rs"]
mod tests;
