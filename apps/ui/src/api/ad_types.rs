use crate::api::media::find_image_source;
use crate::api::types::Product;
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Ad {
    pub id: String,
    pub source: String,
    pub source_url: String,
    pub title: String,
    pub brand: Option<String>,
    pub body: Option<String>,
    pub landing_url: Option<String>,
    pub video_url: Option<String>,
    pub industry: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub image_key: Option<String>,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub platforms: Vec<String>,
    #[serde(default)]
    pub countries: Vec<String>,
    #[serde(default)]
    pub call_to_action: Option<String>,
    #[serde(default)]
    pub landing_domain: Option<String>,
    #[serde(default)]
    pub days_running: Option<i64>,
    #[serde(default)]
    pub last_seen_at: Option<String>,
    #[serde(default)]
    pub days_since_seen: Option<i64>,
    #[serde(default)]
    pub shop_id: Option<String>,
    #[serde(default)]
    pub days_since_found: Option<i64>,
    #[serde(default = "get_one_version")]
    pub version_count: i64,
    #[serde(default)]
    pub live_count: i64,
    #[serde(default)]
    pub is_stopped: bool,
    pub created_at: String,
}

fn get_one_version() -> i64 {
    1
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Technique {
    pub hook: String,
    pub offer: String,
    pub call_to_action: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct AdDetail {
    #[serde(flatten)]
    pub ad: Ad,
    pub technique: Option<Technique>,
    #[serde(default)]
    pub product: Option<Product>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Advertiser {
    pub brand: String,
    pub ad_count: i64,
    pub video_count: i64,
    pub first_started_at: Option<String>,
    pub longest_days: Option<i64>,
    pub landing_domain: Option<String>,
    pub shop_id: Option<String>,
    pub last_seen_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct AdReasons {
    pub start: String,
    pub offer: String,
    pub last_sentence: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct AdReading {
    pub has_words: bool,
    pub reasons: Option<AdReasons>,
}

impl Ad {
    pub fn image_source(&self) -> Option<String> {
        find_image_source(self.image_key.as_deref(), self.image_url.as_deref())
    }
}
