use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::error::DomainError;

const MAX_FOLDER_NAME: usize = 60;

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
    #[serde(default)]
    pub share_token: Option<String>,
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

#[cfg(test)]
#[path = "folder_tests.rs"]
mod tests;
