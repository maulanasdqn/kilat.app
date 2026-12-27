use chrono::{DateTime, Utc};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::port::Result;
use kilat_core::domain::product_stock::ProductStock;
use kilat_core::domain::shop::{get_currency_decimals, ShopDraft};
use kilat_core::domain::site_stack::{build_site_stack, SiteStack, SiteTrace};
use serde_json::Value;

use super::count_text::parse_minor_units;
use super::page_value::{is_web_url, read_script_value, read_text};
use super::shop_profile::{build_niches, find_opened_at};

const SCRIPT: &str = include_str!("scripts/shopify.js");
const SIZES: &str = include_str!("scripts/sizes.js");
const SIZES_PLACE: &str = "READ_SIZES";
const ONE_PAGE: &str = "MAX_PAGES = 1;";
const ALL_PAGES: &str = "MAX_PAGES = 4;";
const SOURCE: &str = "shopify";
const MAX_DOMAIN_CHARS: usize = 253;
const BLOCKED_SUFFIXES: [&str; 4] = [".local", ".internal", ".localhost", ".svc"];

pub(super) fn set_sizes(script: &str) -> String {
    script.replacen(SIZES_PLACE, SIZES.trim(), 1)
}

pub fn build_script(is_full: bool) -> String {
    let script = set_sizes(SCRIPT);
    if is_full {
        script.replacen(ONE_PAGE, ALL_PAGES, 1)
    } else {
        script
    }
}

pub(super) fn read_stock(item: &Value, currency: &str) -> ProductStock {
    let lowest = read_text(item, "/lowest_price");
    let decimals = get_currency_decimals(currency);
    ProductStock {
        is_sold_out: item["is_sold_out"] == true,
        has_more_prices: item["has_more_prices"] == true,
        lowest_price: lowest.and_then(|text| parse_minor_units(&text, decimals)),
    }
}

pub fn build_url(query: &str) -> Result<String> {
    let domain = validate_domain(query)?;
    Ok(format!("https://{domain}/"))
}

pub fn is_other_site(extracted: &Value) -> bool {
    read_script_value(extracted).is_ok_and(|value| value["is_other_site"] == true)
}

pub fn read_shop(extracted: &Value) -> Result<(ShopDraft, Vec<ProductDraft>)> {
    let value = read_script_value(extracted)?;
    let mut shop = value
        .get("shop")
        .and_then(build_shop)
        .ok_or_else(build_missing_meta_error)?;
    let items = value
        .get("products")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let products: Vec<ProductDraft> = items
        .iter()
        .filter_map(|item| build_product(item, &shop))
        .collect();
    shop.niches = build_niches(
        items
            .iter()
            .filter_map(|item| item["product_type"].as_str()),
    );
    shop.opened_at = find_opened_at(products.iter().filter_map(|row| row.launched_at));
    shop.stack = read_site_stack(&value);
    Ok((shop, products))
}

fn read_site_stack(value: &Value) -> Option<SiteStack> {
    let trace = value.get("stack").cloned()?;
    let trace: SiteTrace = serde_json::from_value(trace).ok()?;
    Some(build_site_stack(&trace))
}

pub fn validate_domain(query: &str) -> Result<String> {
    let lowered = query.trim().to_ascii_lowercase();
    let without_scheme = lowered
        .strip_prefix("https://")
        .or_else(|| lowered.strip_prefix("http://"))
        .unwrap_or(&lowered);
    let domain = without_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    if !is_public_domain(domain) {
        return Err(DomainError::InvalidInput(format!(
            "\"{}\" is not a public shop domain. Send a domain such as allbirds.com.",
            query.trim()
        )));
    }
    Ok(domain.to_string())
}

fn is_public_domain(domain: &str) -> bool {
    let has_valid_letters = domain
        .chars()
        .all(|letter| letter.is_ascii_alphanumeric() || letter == '.' || letter == '-');
    let has_letter_label = domain.chars().any(|letter| letter.is_ascii_alphabetic());
    let is_blocked = BLOCKED_SUFFIXES
        .iter()
        .any(|suffix| domain.ends_with(suffix));
    has_valid_letters
        && has_letter_label
        && !is_blocked
        && domain.contains('.')
        && !domain.starts_with(['.', '-'])
        && domain.len() <= MAX_DOMAIN_CHARS
}

fn build_shop(item: &Value) -> Option<ShopDraft> {
    let domain = validate_domain(&read_text(item, "/domain")?).ok()?;
    Some(ShopDraft {
        source: SOURCE.to_string(),
        name: read_text(item, "/name").unwrap_or_else(|| domain.clone()),
        domain,
        currency: read_text(item, "/currency")?,
        country: read_text(item, "/country"),
        description: read_text(item, "/description"),
        product_count: item.get("product_count").and_then(Value::as_i64),
        ship_country_count: item
            .get("ship_country_count")
            .and_then(Value::as_i64)
            .and_then(|count| i32::try_from(count).ok()),
        niches: Vec::new(),
        opened_at: None,
        stack: None,
    })
}

pub(super) fn build_product(item: &Value, shop: &ShopDraft) -> Option<ProductDraft> {
    let decimals = get_currency_decimals(&shop.currency);
    Some(ProductDraft {
        source: SOURCE.to_string(),
        source_url: read_text(item, "/url").filter(|url| is_web_url(url))?,
        title: read_text(item, "/title")?,
        price: read_text(item, "/price")
            .as_deref()
            .and_then(|text| parse_minor_units(text, decimals)),
        currency: shop.currency.clone(),
        sold_count: None,
        rating: None,
        shop_name: Some(shop.name.clone()),
        image_url: read_text(item, "/image").filter(|url| is_web_url(url)),
        description: read_text(item, "/description"),
        sales_rank: item
            .get("rank")
            .and_then(Value::as_i64)
            .and_then(|rank| i32::try_from(rank).ok()),
        launched_at: read_text(item, "/launched_at")
            .as_deref()
            .and_then(parse_time),
        stock: read_stock(item, &shop.currency),
    })
}

fn parse_time(text: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|time| time.with_timezone(&Utc))
}

fn build_missing_meta_error() -> DomainError {
    DomainError::Upstream("The site did not answer /meta.json.".to_string())
}
