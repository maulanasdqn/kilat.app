use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::ad_fit::find_ad_types;
use super::ad_list::build_landing_domain;
use super::brand_profile::format_short_text;
use super::error::DomainError;
use super::marketing::{Ad, AdDraft};
use super::media::build_picture_key;
use super::port::Result;

pub const ADDED_SOURCE: &str = "added";
const MAX_TITLE: usize = 120;
const MAX_BRAND: usize = 120;
const MAX_WORDS: usize = 5000;
const UNDO_SECONDS: i64 = 60;
const UNSAVED_HOURS: i64 = 24;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddedAd {
    pub id: Uuid,
    pub workspace_id: Uuid,
    #[serde(flatten)]
    pub details: AdDraft,
    pub image_key: Option<String>,
    pub last_seen_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AddedMark {
    pub id: Uuid,
    pub image_key: Option<String>,
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub places: Vec<AddedPlace>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AddedPlace {
    pub removed_at: Option<DateTime<Utc>>,
}

#[async_trait]
pub trait AddedAdRepository: Send + Sync {
    async fn save_added(&self, ad: &AddedAd) -> Result<()>;
    async fn find_added(&self, workspace_id: Uuid, id: Uuid) -> Result<Option<AddedAd>>;
    async fn list_marks(&self) -> Result<Vec<AddedMark>>;
    async fn delete_added(&self, id: Uuid) -> Result<()>;
}

fn build_added_id(workspace_id: Uuid, source_url: &str) -> Uuid {
    let mut hash = Sha256::new();
    hash.update(workspace_id.as_bytes());
    hash.update(source_url.as_bytes());
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&hash.finalize()[..16]);
    uuid::Builder::from_random_bytes(bytes).into_uuid()
}

pub fn build_added_key(workspace_id: Uuid, bytes: &[u8]) -> String {
    build_picture_key(&[workspace_id.as_bytes(), bytes].concat())
}

fn find_title(words: &str) -> String {
    let mut lines = words.lines().map(str::trim);
    let first = lines.find(|line| !line.is_empty());
    format_short_text(first.unwrap_or_default(), MAX_TITLE)
}

impl AddedAd {
    pub fn build(workspace_id: Uuid, details: AdDraft, now: DateTime<Utc>) -> Self {
        Self {
            id: build_added_id(workspace_id, &details.source_url),
            workspace_id,
            last_seen_at: details.last_shown_at.unwrap_or(now),
            details,
            image_key: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn build_picture(workspace_id: Uuid, key: &str, now: DateTime<Utc>) -> Self {
        let details = AdDraft::build_empty(ADDED_SOURCE, &format!("{ADDED_SOURCE}:{key}"));
        Self {
            image_key: Some(key.to_string()),
            ..Self::build(workspace_id, details, now)
        }
    }

    #[must_use]
    pub fn merge_old(self, old: Self) -> Self {
        let has_words = self.details.body.is_some();
        let words = if has_words { &self } else { &old }.details.clone();
        Self {
            details: AdDraft {
                title: words.title,
                brand: words.brand.or_else(|| self.details.brand.clone()),
                body: words.body,
                ..self.details
            },
            image_key: self.image_key.or(old.image_key),
            created_at: old.created_at,
            ..self
        }
    }

    #[must_use]
    pub fn build_with_picture(self, key: String, now: DateTime<Utc>) -> Self {
        Self {
            image_key: Some(key),
            updated_at: now,
            ..self
        }
    }

    #[must_use]
    pub fn build_with_words(self, (brand, words): (&str, &str), now: DateTime<Utc>) -> Self {
        let brand = format_short_text(brand, MAX_BRAND);
        let words = words.trim();
        Self {
            details: AdDraft {
                title: find_title(words),
                brand: Some(brand).filter(|name| !name.is_empty()),
                body: Some(words.to_string()),
                ..self.details
            },
            updated_at: now,
            ..self
        }
    }

    pub fn build_ad(self, now: DateTime<Utc>) -> Ad {
        let details = self.details;
        let last = self.last_seen_at;
        let days = details.started_at.map(|day| (last - day).num_days().max(0));
        Ad {
            id: self.id,
            tenant_id: self.workspace_id,
            product_types: find_ad_types(&details),
            landing_domain: details
                .landing_url
                .as_deref()
                .and_then(build_landing_domain),
            days_running: days,
            last_seen_at: Some(last),
            days_since_seen: Some((now - last).num_days().max(0)),
            shop_id: None,
            image_key: self.image_key,
            days_since_found: Some((now - self.created_at).num_days().max(0)),
            version_count: 1,
            live_count: 0,
            is_stopped: false,
            created_at: self.created_at,
            details,
        }
    }
}

impl AddedMark {
    pub fn is_lost(&self, now: DateTime<Utc>) -> bool {
        if self.places.iter().any(|place| place.removed_at.is_none()) {
            return false;
        }
        let removed = self.places.iter().filter_map(|place| place.removed_at);
        match removed.max().filter(|day| *day >= self.updated_at) {
            Some(day) => day + Duration::seconds(UNDO_SECONDS) <= now,
            None => self.updated_at + Duration::hours(UNSAVED_HOURS) <= now,
        }
    }
}

pub fn validate_added_words(words: &str) -> Result<()> {
    let count = words.trim().chars().count();
    if count > MAX_WORDS {
        return Err(DomainError::InvalidInput(format!(
            "The ad has {count} characters. Use {MAX_WORDS} or fewer."
        )));
    }
    Ok(())
}

#[cfg(test)]
#[path = "added_ad_tests.rs"]
mod tests;
