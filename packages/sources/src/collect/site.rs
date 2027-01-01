use kilat_core::domain::brand_site::{SiteItem, SiteProfile};
use kilat_core::domain::country::find_country;
use kilat_core::domain::entity::ScrapeJobRequest;
use kilat_core::domain::port::Result;
use serde_json::Value;

use super::page_value::{is_web_url, read_script_value, read_text};
use super::{build_page_request, shopify, SourcePlan};

const SCRIPT: &str = include_str!("scripts/site.js");
const SITE_SETTLE_MS: u32 = 2_000;
const MAX_ITEMS: usize = 60;
const MAX_TEXTS: usize = 200;
const MAX_PICTURES: usize = 12;
const MAX_SHIP_COUNTRIES: usize = 300;
const COLOR_LENGTH: usize = 7;

pub fn build_site_request(domain: &str) -> Result<ScrapeJobRequest> {
    let plan = SourcePlan {
        url: shopify::build_url(domain)?,
        script: Some(SCRIPT.to_string()),
        wait_for_api: None,
    };
    Ok(ScrapeJobRequest {
        wait_ms: SITE_SETTLE_MS,
        ..build_page_request(plan)
    })
}

fn is_color(text: &str) -> bool {
    text.len() == COLOR_LENGTH
        && text.starts_with('#')
        && text[1..].chars().all(|letter| letter.is_ascii_hexdigit())
}

fn read_items(value: &Value) -> Vec<SiteItem> {
    let items = value.get("products").and_then(Value::as_array);
    let items = items.into_iter().flatten().take(MAX_ITEMS);
    items
        .filter_map(|item| {
            Some(SiteItem {
                title: read_text(item, "/title")?,
                kind: read_text(item, "/type"),
            })
        })
        .collect()
}

fn read_pictures(value: &Value) -> Vec<String> {
    let links = value.get("pictures").and_then(Value::as_array);
    let links = links.into_iter().flatten().filter_map(Value::as_str);
    let links = links.filter(|url| is_web_url(url)).take(MAX_PICTURES);
    links.map(str::to_string).collect()
}

fn read_texts(value: &Value) -> Vec<String> {
    let texts = value.get("texts").and_then(Value::as_array);
    let texts = texts.into_iter().flatten().take(MAX_TEXTS);
    texts
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

fn read_ship_countries(value: &Value) -> Vec<String> {
    let codes = value.get("shipCountries").and_then(Value::as_array);
    let codes = codes.into_iter().flatten().take(MAX_SHIP_COUNTRIES);
    let codes = codes.filter_map(Value::as_str).filter_map(find_country);
    codes.map(|country| country.code.to_string()).collect()
}

pub fn read_site(extracted: &Value) -> Result<SiteProfile> {
    let value = read_script_value(extracted)?;
    let colors = value.get("colors").and_then(Value::as_array);
    let colors = colors.into_iter().flatten().filter_map(Value::as_str);
    Ok(SiteProfile {
        name: read_text(&value, "/name"),
        title: read_text(&value, "/title"),
        description: read_text(&value, "/description"),
        language: read_text(&value, "/language"),
        country: read_text(&value, "/country"),
        ship_countries: read_ship_countries(&value),
        logo_url: read_text(&value, "/logo").filter(|url| is_web_url(url)),
        colors: colors
            .filter(|text| is_color(text))
            .map(str::to_string)
            .collect(),
        items: read_items(&value),
        texts: read_texts(&value),
        pictures: read_pictures(&value),
    })
}
