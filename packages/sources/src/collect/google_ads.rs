use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::AdDraft;
use kilat_core::domain::port::Result;
use reqwest::Url;
use serde_json::Value;

use super::page_value::{find_api_value, read_text};

pub const API_PART: &str = "SearchCreatives";
const CENTER_URL: &str = "https://adstransparency.google.com/";
const SOURCE: &str = "google_ads";

pub fn build_url(domain: &str) -> Result<String> {
    if !domain.contains('.') || domain.contains(['/', ' ']) {
        return Err(DomainError::InvalidInput(format!(
            "The google_ads query \"{domain}\" is not a domain. Send an advertiser domain, for example skintific.com."
        )));
    }
    Url::parse_with_params(CENTER_URL, [("region", "ID"), ("domain", domain)])
        .map(String::from)
        .map_err(|err| DomainError::InvalidInput(format!("The domain makes a bad URL: {err}.")))
}

pub fn read_ads(extracted: &Value) -> Result<Vec<AdDraft>> {
    let response = find_api_value(extracted, API_PART)?;
    let creatives = response.get("1").and_then(Value::as_array);
    Ok(creatives
        .map(|items| items.iter().filter_map(build_ad).collect())
        .unwrap_or_default())
}

fn build_ad(item: &Value) -> Option<AdDraft> {
    let advertiser_id = read_text(item, "/1")?;
    let creative_id = read_text(item, "/2")?;
    let advertiser = read_text(item, "/12")?;
    let domain = read_text(item, "/14");
    Some(AdDraft {
        source: SOURCE.to_string(),
        source_url: format!(
            "{CENTER_URL}advertiser/{advertiser_id}/creative/{creative_id}?region=ID"
        ),
        title: format!("{advertiser} ad"),
        brand: Some(advertiser),
        body: None,
        landing_url: domain.map(|name| format!("https://{name}")),
        video_url: None,
        industry: None,
        objective: None,
        like_count: None,
        click_rate: None,
        image_url: find_image_url(item),
        started_at: None,
        platforms: Vec::new(),
        call_to_action: None,
    })
}

fn find_image_url(item: &Value) -> Option<String> {
    let markup = read_text(item, "/3/3/2")?;
    let start = markup.find("src=\"")? + "src=\"".len();
    let length = markup[start..].find('"')?;
    Some(markup[start..start + length].to_string())
}
