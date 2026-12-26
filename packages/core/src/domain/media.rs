use std::fmt::Write;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

pub const MEDIA_PATH: &str = "/api/v1/media/";
pub const IMAGE_PREFIX: &str = "images/";
pub const SMALL_PREFIX: &str = "small/";
const SQUARE_PREFIX: &str = "square/";
const WIDE_PREFIX: &str = "wide/";
pub const VIDEO_PREFIX: &str = "videos/";
pub const FAILED_IMAGE_KEY: &str = "";
const IMAGE_HASH_LENGTH: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaObject {
    pub bytes: Vec<u8>,
    pub content_type: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImageOwner {
    Ad,
    Product,
}

impl ImageOwner {
    pub fn table(self) -> &'static str {
        match self {
            Self::Ad => "ads",
            Self::Product => "products",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageTarget {
    pub kind: ImageOwner,
    pub id: Uuid,
    pub image_url: String,
}

pub fn build_image_key(url: &str) -> String {
    build_picture_key(url.as_bytes())
}

pub fn build_picture_key(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let hash = digest.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    });
    format!("{IMAGE_PREFIX}{hash}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum PictureSize {
    Small,
    Square,
    Wide,
}

impl PictureSize {
    pub const ALL: [Self; 3] = [Self::Small, Self::Square, Self::Wide];

    fn get_name(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Square => "square",
            Self::Wide => "wide",
        }
    }

    pub fn build_key(self, key: &str) -> String {
        let hash = key.strip_prefix(IMAGE_PREFIX).unwrap_or(key);
        let prefix = match self {
            Self::Small => SMALL_PREFIX,
            Self::Square => SQUARE_PREFIX,
            Self::Wide => WIDE_PREFIX,
        };
        format!("{prefix}{hash}")
    }
}

pub fn build_video_key(file_name: &str) -> String {
    format!("{VIDEO_PREFIX}{file_name}")
}

pub fn is_public_key(key: &str) -> bool {
    key.strip_prefix(IMAGE_PREFIX).is_some_and(|hash| {
        hash.len() == IMAGE_HASH_LENGTH && hash.chars().all(|letter| letter.is_ascii_hexdigit())
    })
}

pub fn build_picture_link(site_url: &str, key: Option<&str>, size: PictureSize) -> Option<String> {
    let key = key.filter(|key| is_public_key(key))?;
    let home = site_url.trim_end_matches('/');
    Some(format!("{home}{MEDIA_PATH}{key}?size={}", size.get_name()))
}

#[cfg(test)]
#[path = "media_tests.rs"]
mod tests;
