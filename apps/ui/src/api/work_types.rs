use serde::Deserialize;

use crate::api::media::find_image_source;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct WorkImage {
    pub image_key: Option<String>,
    pub image_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct RivalNews {
    pub brand: String,
    pub ad_count: i64,
    pub image: Option<WorkImage>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct OwnWork {
    pub posts: i64,
    pub used_posts: i64,
    pub saved_ads: i64,
    #[serde(default)]
    pub brands: usize,
    pub planned: Vec<String>,
    #[serde(default)]
    pub planned_brands: Vec<Vec<String>>,
    pub image: Option<WorkImage>,
    pub news: Option<RivalNews>,
    pub has_open_ads: bool,
}

impl WorkImage {
    pub fn find_source(&self) -> Option<String> {
        find_image_source(self.image_key.as_deref(), self.image_url.as_deref())
    }
}
