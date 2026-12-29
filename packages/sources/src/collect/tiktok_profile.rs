use chrono::{DateTime, Utc};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::port::Result;
use kilat_core::domain::tiktok_profile::{TikTokProfile, TikTokVideo};
use reqwest::Url;
use serde_json::Value;

use super::page_value::{find_api_value, is_web_url, read_script_value, read_text};

pub const SCRIPT: &str = include_str!("scripts/tiktok_profile.js");
pub const API_PART: &str = "api/post/item_list";
const PROFILE_URL: &str = "https://www.tiktok.com/@";
const MAX_VIDEOS: usize = 30;

pub fn build_url(handle: &str) -> Result<String> {
    let url = format!("{PROFILE_URL}{}", handle.trim());
    Url::parse(&url).map(String::from).map_err(|err| {
        DomainError::InvalidInput(format!("The handle \"{handle}\" makes a bad URL: {err}."))
    })
}

fn read_count(item: &Value, pointer: &str) -> Option<i64> {
    let value = item.pointer(pointer)?;
    value.as_i64().or_else(|| value.as_str()?.parse().ok())
}

fn build_video(item: &Value) -> Option<TikTokVideo> {
    let id = read_text(item, "/id")?;
    let seconds = read_count(item, "/createTime");
    Some(TikTokVideo {
        id,
        caption: read_text(item, "/desc"),
        cover_url: read_text(item, "/video/cover").filter(|url| is_web_url(url)),
        play_count: read_count(item, "/stats/playCount"),
        like_count: read_count(item, "/stats/diggCount"),
        posted_at: seconds.and_then(|seconds| DateTime::<Utc>::from_timestamp(seconds, 0)),
    })
}

fn read_videos(extracted: &Value) -> Vec<TikTokVideo> {
    let answer = find_api_value(extracted, API_PART).unwrap_or_default();
    let items = answer.pointer("/itemList").and_then(Value::as_array);
    let videos = items.into_iter().flatten().filter_map(build_video);
    videos.take(MAX_VIDEOS).collect()
}

pub fn read_profile(extracted: &Value, handle: &str) -> Result<Option<TikTokProfile>> {
    let value = read_script_value(extracted)?;
    if value.is_null() {
        return Ok(None);
    }
    Ok(Some(TikTokProfile {
        handle: handle.trim().to_lowercase(),
        nickname: read_text(&value, "/nickname"),
        follower_count: read_count(&value, "/follower_count"),
        like_count: read_count(&value, "/like_count"),
        video_count: read_count(&value, "/video_count"),
        is_verified: value
            .pointer("/is_verified")
            .and_then(Value::as_bool)
            .unwrap_or_default(),
        videos: read_videos(extracted),
    }))
}

#[cfg(test)]
#[path = "tiktok_profile_tests.rs"]
mod tests;
