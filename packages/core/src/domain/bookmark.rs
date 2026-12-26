use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::added_ad::ADDED_SOURCE;
use super::brand_profile::format_short_text;
use super::error::DomainError;
use super::marketing::{Ad, Product};

const MAX_TITLE: usize = 200;
const MAX_NOTE: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum BookmarkKind {
    Shop,
    Ad,
    Product,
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

#[derive(Debug, Clone, Serialize)]
pub struct BookmarkCopy {
    #[serde(flatten)]
    pub details: BookmarkDraft,
    pub image_key: Option<String>,
    pub ad: Option<Ad>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Bookmark {
    pub id: Uuid,
    pub folder_id: Uuid,
    #[serde(flatten)]
    pub details: BookmarkDraft,
    #[serde(default)]
    pub image_key: Option<String>,
    #[serde(default)]
    pub ad: Option<Ad>,
    #[serde(default)]
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct SavedRef {
    pub id: Uuid,
    pub folder_id: Uuid,
    pub kind: BookmarkKind,
    pub target_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, utoipa::ToSchema)]
pub struct NoteDraft {
    pub note: String,
}

impl BookmarkCopy {
    pub fn build_ad(ad: Ad) -> Self {
        let has_page = ad.details.source != ADDED_SOURCE;
        Self {
            details: BookmarkDraft {
                kind: BookmarkKind::Ad,
                target_id: ad.id,
                title: format_short_text(&ad.details.title, MAX_TITLE),
                image_url: ad.details.image_url.clone(),
                link: has_page.then(|| ad.details.source_url.clone()),
            },
            image_key: ad.image_key.clone(),
            ad: Some(ad),
        }
    }

    pub fn build_product(product: &Product) -> Self {
        Self {
            details: BookmarkDraft {
                kind: BookmarkKind::Product,
                target_id: product.id,
                title: format_short_text(&product.details.title, MAX_TITLE),
                image_url: product.details.image_url.clone(),
                link: Some(product.details.source_url.clone()),
            },
            image_key: product.image_key.clone(),
            ad: None,
        }
    }

    pub fn build_plain(draft: &BookmarkDraft) -> Result<Self, DomainError> {
        Ok(Self {
            details: validate_bookmark_draft(draft)?,
            image_key: None,
            ad: None,
        })
    }
}

impl Bookmark {
    pub fn set_ad(&mut self, found: Option<Ad>) {
        let is_found = found.is_some();
        let saved_at = self.created_at;
        self.ad = found.or_else(|| self.ad.take());
        let Some(ad) = self.ad.as_mut().filter(|_| !is_found) else {
            return;
        };
        let now = Utc::now();
        ad.days_since_seen = ad.last_seen_at.map(|day| (now - day).num_days());
        let days_kept = (now - saved_at).num_days();
        ad.days_since_found = ad.days_since_found.map(|days| days + days_kept);
    }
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

pub fn validate_note(draft: &NoteDraft) -> Result<Option<String>, DomainError> {
    let note = draft.note.trim();
    let length = note.chars().count();
    if length > MAX_NOTE {
        return Err(DomainError::InvalidInput(format!(
            "The note has {length} characters. Use {MAX_NOTE} or fewer."
        )));
    }
    Ok(Some(note.to_string()).filter(|text| !text.is_empty()))
}

#[cfg(test)]
#[path = "bookmark_tests.rs"]
mod tests;
