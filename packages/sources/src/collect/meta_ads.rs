use chrono::{DateTime, Utc};
use kilat_core::domain::country::Country;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::AdDraft;
use kilat_core::domain::meta_page::is_page_id;
use kilat_core::domain::port::Result;
use reqwest::Url;
use serde_json::Value;

use super::page_value::{is_web_url, read_script_items, read_text};

const SCRIPT: &str = include_str!("scripts/meta_ads.js");
const SCROLL_MARK: &str = "__SCROLL_MS__";
const PAGE_SCROLL_MS: u32 = 55_000;
const LIBRARY_URL: &str = "https://www.facebook.com/ads/library/";
const SOURCE: &str = "meta_ads";
const TEMPLATE_MARK: &str = "{{";
const MAX_TITLE_CHARS: usize = 120;

pub fn build_url(query: &str, country: Country) -> Result<String> {
    let parameters = [
        ("active_status", "active"),
        ("ad_type", "all"),
        ("country", country.code),
        ("q", query),
        ("search_type", "keyword_unordered"),
        ("media_type", "all"),
    ];
    Url::parse_with_params(LIBRARY_URL, parameters)
        .map(String::from)
        .map_err(|err| DomainError::InvalidInput(format!("The query makes a bad URL: {err}.")))
}

pub fn build_script(is_page: bool) -> String {
    let scroll_ms = if is_page { PAGE_SCROLL_MS } else { 0 };
    SCRIPT.replace(SCROLL_MARK, &scroll_ms.to_string())
}

pub fn build_page_url(page_id: &str, country: Country) -> Result<String> {
    if !is_page_id(page_id) {
        return Err(DomainError::InvalidInput(format!(
            "The Meta page id \"{page_id}\" has other characters than digits. Send the number of the page."
        )));
    }
    let parameters = [
        ("active_status", "active"),
        ("ad_type", "all"),
        ("country", country.code),
        ("view_all_page_id", page_id),
        ("search_type", "page"),
        ("media_type", "all"),
    ];
    Url::parse_with_params(LIBRARY_URL, parameters)
        .map(String::from)
        .map_err(|err| DomainError::InvalidInput(format!("The page id makes a bad URL: {err}.")))
}

pub fn build_ad_url(id: &str) -> String {
    format!("{LIBRARY_URL}?id={id}")
}

pub fn read_ads(extracted: &Value) -> Result<Vec<AdDraft>> {
    let items = read_script_items(extracted)?;
    Ok(items.iter().filter_map(build_ad).collect())
}

fn build_ad(item: &Value) -> Option<AdDraft> {
    let id = read_text(item, "/id")?;
    let brand = read_text(item, "/brand");
    let body = read_text(item, "/body").filter(|text| !is_template(text));
    let title = find_title(read_text(item, "/title"), body.as_deref(), brand.as_deref())?;
    Some(AdDraft {
        source: SOURCE.to_string(),
        source_url: build_ad_url(&id),
        title,
        brand,
        body,
        landing_url: read_text(item, "/landing_url").filter(|url| is_web_url(url)),
        video_url: read_text(item, "/video_url").filter(|url| is_web_url(url)),
        industry: read_text(item, "/categories/0"),
        objective: None,
        like_count: None,
        click_rate: None,
        image_url: read_text(item, "/image_url").filter(|url| is_web_url(url)),
        started_at: find_start_time(item),
        platforms: read_platforms(item),
        call_to_action: read_text(item, "/cta"),
        last_shown_at: None,
        countries: Vec::new(),
    })
}

fn find_start_time(item: &Value) -> Option<DateTime<Utc>> {
    let seconds = item.pointer("/start_date").and_then(Value::as_i64)?;
    DateTime::from_timestamp(seconds, 0)
}

fn read_platforms(item: &Value) -> Vec<String> {
    let names = item.pointer("/platforms").and_then(Value::as_array);
    names
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_lowercase)
        .collect()
}

fn is_template(text: &str) -> bool {
    let trimmed = text.trim();
    trimmed.starts_with(TEMPLATE_MARK) && trimmed.ends_with("}}")
}

fn find_title(title: Option<String>, body: Option<&str>, brand: Option<&str>) -> Option<String> {
    let usable_title = title.filter(|text| !text.contains(TEMPLATE_MARK));
    let body_line = body.and_then(|text| {
        text.lines()
            .find(|line| !line.trim().is_empty() && !line.contains(TEMPLATE_MARK))
    });
    let chosen = usable_title.or_else(|| body_line.or(brand).map(str::to_string))?;
    Some(chosen.trim().chars().take(MAX_TITLE_CHARS).collect())
}

#[cfg(test)]
#[path = "meta_ads_tests.rs"]
mod tests;
