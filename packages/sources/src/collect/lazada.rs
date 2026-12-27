use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::port::Result;
use kilat_core::domain::product_stock::ProductStock;
use reqwest::Url;
use serde_json::Value;

use super::count_text::{parse_rupiah, parse_sold_count};
use super::page_value::{is_web_url, read_script_items, read_text};

pub const SCRIPT: &str = include_str!("scripts/lazada.js");
const CATALOG_URL: &str = "https://www.lazada.co.id/catalog/";
const SOURCE: &str = "lazada";

pub fn build_url(query: &str) -> Result<String> {
    Url::parse_with_params(CATALOG_URL, [("q", query)])
        .map(String::from)
        .map_err(|err| DomainError::InvalidInput(format!("The query makes a bad URL: {err}.")))
}

pub fn read_products(extracted: &Value) -> Result<Vec<ProductDraft>> {
    let items = read_script_items(extracted)?;
    Ok(items.iter().filter_map(build_product).collect())
}

fn build_product(item: &Value) -> Option<ProductDraft> {
    Some(ProductDraft {
        source: SOURCE.to_string(),
        source_url: read_text(item, "/url").filter(|url| is_web_url(url))?,
        title: read_text(item, "/title")?,
        price: read_text(item, "/price").as_deref().and_then(parse_rupiah),
        currency: "IDR".to_string(),
        sold_count: read_text(item, "/sold")
            .as_deref()
            .and_then(parse_sold_count),
        rating: None,
        shop_name: None,
        image_url: read_text(item, "/image").filter(|url| is_web_url(url)),
        description: None,
        sales_rank: None,
        launched_at: None,
        stock: ProductStock::default(),
    })
}
