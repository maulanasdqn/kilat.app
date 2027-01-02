use kilat_core::domain::entity::ScrapeJobRequest;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::port::Result;
use kilat_core::domain::post_price::ProductRead;
use kilat_core::domain::shop::{get_currency_decimals, ShopDraft};
use serde_json::Value;

use super::count_text::parse_minor_units;
use super::page_value::{read_script_value, read_text};
use super::{build_page_request, shopify, SourcePlan};

const SCRIPT: &str = include_str!("scripts/shop_product.js");
const PRODUCT_SETTLE_MS: u32 = 1_000;
const MAX_PHOTOS: usize = 5;
const SAFE_START: &str = "https://";
const PRODUCT_PATH: &str = "/products/";

pub fn find_product_handle(link: &str) -> Option<&str> {
    let (_, end) = link.split_once(PRODUCT_PATH)?;
    let handle = end.split(['/', '?', '#']).next()?;
    (!handle.is_empty()).then_some(handle)
}

pub fn build_product_request(link: &str) -> Result<ScrapeJobRequest> {
    let start = shopify::build_url(link)?;
    let handle = find_product_handle(link)
        .ok_or_else(|| DomainError::InvalidInput("This link shows no product.".to_string()))?;
    let start = start.trim_end_matches('/');
    let plan = SourcePlan {
        url: format!("{start}{PRODUCT_PATH}{handle}"),
        script: Some(shopify::set_sizes(SCRIPT)),
        wait_for_api: None,
    };
    Ok(ScrapeJobRequest {
        wait_ms: PRODUCT_SETTLE_MS,
        ..build_page_request(plan)
    })
}

fn list_photos(value: &Value) -> Vec<String> {
    let rows = value["photos"].as_array().into_iter().flatten();
    let links = rows.filter_map(Value::as_str);
    let links = links.filter(|link| link.starts_with(SAFE_START));
    links.take(MAX_PHOTOS).map(str::to_string).collect()
}

pub fn read_product_page(extracted: &Value, currency: &str) -> ProductRead {
    let Ok(value) = read_script_value(extracted) else {
        return ProductRead::Unread;
    };
    if value["is_gone"] == true {
        return ProductRead::Gone;
    }
    let decimals = get_currency_decimals(currency);
    let price = read_text(&value, "/price");
    let price = price.and_then(|text| parse_minor_units(&text, decimals));
    let Some(price) = price else {
        return ProductRead::Unread;
    };
    ProductRead::Found {
        price,
        choices: read_text(&value, "/choices").unwrap_or_default(),
        description: read_text(&value, "/details").unwrap_or_default(),
        photos: list_photos(&value),
        stock: shopify::read_stock(&value, currency),
    }
}

#[derive(Debug, Clone)]
pub enum NewProduct {
    Found(Box<ProductDraft>),
    Gone,
    Unread,
}

pub fn read_new_product(extracted: &Value, shop: &ShopDraft) -> NewProduct {
    let Ok(value) = read_script_value(extracted) else {
        return NewProduct::Unread;
    };
    if value["is_gone"] == true {
        return NewProduct::Gone;
    }
    let draft = shopify::build_product(&value, shop);
    draft.map_or(NewProduct::Unread, |draft| {
        NewProduct::Found(Box::new(draft))
    })
}
