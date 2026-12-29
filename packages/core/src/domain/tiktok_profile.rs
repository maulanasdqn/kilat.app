use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

use super::site_socials::SocialLink;
use super::source_search::SearchTopic;

pub const TIKTOK_SOURCE: &str = "tiktok_profile";
const TIKTOK_NETWORK: &str = "TikTok";
const TIKTOK_HOST: &str = "tiktok.com";
const HANDLE_MARK: char = '@';
const MAX_HANDLE_CHARS: usize = 40;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct TikTokVideo {
    pub id: String,
    pub caption: Option<String>,
    pub cover_url: Option<String>,
    pub play_count: Option<i64>,
    pub like_count: Option<i64>,
    pub posted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct TikTokProfile {
    pub handle: String,
    pub nickname: Option<String>,
    pub follower_count: Option<i64>,
    pub like_count: Option<i64>,
    pub video_count: Option<i64>,
    pub is_verified: bool,
    #[serde(default)]
    pub videos: Vec<TikTokVideo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct TikTokPoint {
    pub found_at: DateTime<Utc>,
    pub follower_count: Option<i64>,
    pub like_count: Option<i64>,
    pub video_count: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct TikTokFigures {
    pub handle: Option<String>,
    pub profile: Option<TikTokProfile>,
    pub history: Vec<TikTokPoint>,
}

fn is_tiktok_host(host: &str) -> bool {
    host == TIKTOK_HOST || host.ends_with(&format!(".{TIKTOK_HOST}"))
}

fn is_handle(text: &str) -> bool {
    let is_handle_char =
        |letter: char| letter.is_ascii_alphanumeric() || letter == '.' || letter == '_';
    !text.is_empty() && text.len() <= MAX_HANDLE_CHARS && text.chars().all(is_handle_char)
}

pub fn find_tiktok_handle(socials: &[SocialLink]) -> Option<String> {
    let link = socials.iter().find(|link| link.network == TIKTOK_NETWORK)?;
    let url = Url::parse(&link.url).ok()?;
    if !is_tiktok_host(url.host_str()?) {
        return None;
    }
    let first = url.path_segments()?.next()?;
    let handle = first.strip_prefix(HANDLE_MARK)?.to_lowercase();
    is_handle(&handle).then_some(handle)
}

pub fn build_tiktok_topic(handle: &str) -> Option<SearchTopic> {
    is_handle(handle).then(|| SearchTopic::build(TIKTOK_SOURCE, handle, None))
}

#[cfg(test)]
#[path = "tiktok_profile_tests.rs"]
mod tests;
