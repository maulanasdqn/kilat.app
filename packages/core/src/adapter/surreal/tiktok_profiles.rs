use chrono::Utc;
use serde_json::json;

use crate::adapter::surreal::SurrealStore;
use crate::domain::port::Result;
use crate::domain::tiktok_profile::{TikTokFigures, TikTokPoint, TikTokProfile};

const DAY_FORMAT: &str = "%Y-%m-%d";
const SAVE_PROFILE: &str = "UPSERT type::record('tiktok_profiles', [$profile.handle, $day]) \
    CONTENT object::extend($profile, { found_at: time::now() })";
const FIND_LATEST: &str = "SELECT handle, nickname, follower_count, like_count, video_count, \
    is_verified, videos ?? [] AS videos FROM tiktok_profiles WHERE handle = $handle \
    ORDER BY found_at DESC LIMIT 1";
const LIST_HISTORY: &str = "SELECT found_at, follower_count, like_count, video_count \
    FROM tiktok_profiles WHERE handle = $handle AND found_at > time::now() - 84d \
    ORDER BY found_at";

pub async fn save_tiktok_profile(store: &SurrealStore, profile: &TikTokProfile) -> Result<()> {
    let day = Utc::now().format(DAY_FORMAT).to_string();
    store
        .run(SAVE_PROFILE, json!({ "profile": profile, "day": day }))
        .await
}

pub async fn load_tiktok_figures(store: &SurrealStore, handle: &str) -> Result<TikTokFigures> {
    let vars = json!({ "handle": handle });
    let profile: Option<TikTokProfile> = store.find_row(FIND_LATEST, vars.clone()).await?;
    let history: Vec<TikTokPoint> = store.load_rows(LIST_HISTORY, vars).await?;
    Ok(TikTokFigures {
        handle: Some(handle.to_string()),
        profile,
        history,
    })
}
