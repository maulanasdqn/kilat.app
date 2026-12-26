use serde::Deserialize;
use serde_json::json;

use crate::api::ad_types::Ad;
use crate::api::client::send_json;
use crate::api::client::update_json;
use crate::api::client::ApiError;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct AddedAd {
    pub ad: Ad,
    pub has_words: bool,
}

pub async fn read_ad_link(link: &str) -> Result<AddedAd, ApiError> {
    send_json("/ads/added/links", &json!({ "link": link.trim() })).await
}

pub async fn save_ad_words(id: &str, (brand, words): (&str, &str)) -> Result<AddedAd, ApiError> {
    let body = json!({ "brand": brand.trim(), "words": words.trim() });
    update_json(&format!("/ads/added/{id}"), &body).await
}
