use serde::Deserialize;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct TikTokVideo {
    pub id: String,
    #[serde(default)]
    pub caption: Option<String>,
    #[serde(default)]
    pub cover_url: Option<String>,
    #[serde(default)]
    pub play_count: Option<i64>,
    #[serde(default)]
    pub like_count: Option<i64>,
    #[serde(default)]
    pub posted_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct TikTokProfile {
    pub handle: String,
    #[serde(default)]
    pub nickname: Option<String>,
    #[serde(default)]
    pub follower_count: Option<i64>,
    #[serde(default)]
    pub like_count: Option<i64>,
    #[serde(default)]
    pub video_count: Option<i64>,
    #[serde(default)]
    pub is_verified: bool,
    #[serde(default)]
    pub videos: Vec<TikTokVideo>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct TikTokPoint {
    pub found_at: String,
    #[serde(default)]
    pub follower_count: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct TikTokFigures {
    #[serde(default)]
    pub handle: Option<String>,
    #[serde(default)]
    pub profile: Option<TikTokProfile>,
    #[serde(default)]
    pub history: Vec<TikTokPoint>,
}
