use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::error::DomainError;

const MAX_FOLDER_NAME: usize = 60;
const MAX_TITLE: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum BookmarkKind {
    Shop,
    Ad,
    Product,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct FolderDraft {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Folder {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    #[serde(default)]
    pub bookmark_count: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct BookmarkDraft {
    pub kind: BookmarkKind,
    pub target_id: Uuid,
    pub title: String,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub link: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Bookmark {
    pub id: Uuid,
    pub folder_id: Uuid,
    #[serde(flatten)]
    pub details: BookmarkDraft,
    pub created_at: DateTime<Utc>,
}

pub fn validate_folder_draft(draft: &FolderDraft) -> Result<FolderDraft, DomainError> {
    let name = draft.name.trim();
    if name.is_empty() || name.chars().count() > MAX_FOLDER_NAME {
        return Err(DomainError::InvalidInput(format!(
            "The folder name \"{name}\" is not valid. Use 1 to {MAX_FOLDER_NAME} characters."
        )));
    }
    Ok(FolderDraft {
        name: name.to_string(),
    })
}

pub fn validate_bookmark_draft(draft: &BookmarkDraft) -> Result<BookmarkDraft, DomainError> {
    let title = draft.title.trim();
    if title.is_empty() || title.chars().count() > MAX_TITLE {
        return Err(DomainError::InvalidInput(format!(
            "The bookmark title \"{title}\" is not valid. Use 1 to {MAX_TITLE} characters."
        )));
    }
    Ok(BookmarkDraft {
        title: title.to_string(),
        ..draft.clone()
    })
}

#[cfg(test)]
#[path = "folder_tests.rs"]
mod tests;
