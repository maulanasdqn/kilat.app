use chrono::{DateTime, Utc};
use kilat_core::domain::country::Country;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::AdDraft;
use kilat_core::domain::port::Result;
use reqwest::Url;
use serde_json::Value;

use super::page_value::{find_api_value, read_text};

pub const API_PART: &str = "SearchCreatives";
const CENTER_URL: &str = "https://adstransparency.google.com/";
pub const SOURCE: &str = "google_ads";

pub fn build_url(domain: &str, country: Country) -> Result<String> {
    if !domain.contains('.') || domain.contains(['/', ' ']) {
        return Err(DomainError::InvalidInput(format!(
            "The google_ads query \"{domain}\" is not a domain. Send an advertiser domain, for example skintific.com."
        )));
    }
    Url::parse_with_params(CENTER_URL, [("region", country.code), ("domain", domain)])
        .map(String::from)
        .map_err(|err| DomainError::InvalidInput(format!("The domain makes a bad URL: {err}.")))
}

pub fn build_ad_url(brand: &str, ad: &str) -> String {
    format!("{CENTER_URL}advertiser/{brand}/creative/{ad}")
}

pub fn build_title(brand: &str) -> String {
    format!("{brand} on Google")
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
        source_url: build_ad_url(&advertiser_id, &creative_id),
        title: build_title(&advertiser),
        brand: Some(advertiser),
        body: None,
        landing_url: domain.map(|name| format!("https://{name}")),
        video_url: None,
        industry: None,
        objective: None,
        like_count: None,
        click_rate: None,
        image_url: find_image_url(item),
        started_at: read_time(item, "/6/1"),
        platforms: Vec::new(),
        call_to_action: None,
        last_shown_at: read_time(item, "/7/1"),
        countries: Vec::new(),
    })
}

fn read_time(item: &Value, pointer: &str) -> Option<DateTime<Utc>> {
    let seconds = read_text(item, pointer)?.parse().ok()?;
    DateTime::from_timestamp(seconds, 0)
}

fn find_image_url(item: &Value) -> Option<String> {
    let markup = read_text(item, "/3/3/2")?;
    let start = markup.find("src=\"")? + "src=\"".len();
    let length = markup[start..].find('"')?;
    Some(markup[start..start + length].to_string())
}
