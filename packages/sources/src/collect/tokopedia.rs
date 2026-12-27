use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::port::Result;
use kilat_core::domain::product_stock::ProductStock;
use reqwest::Url;
use serde_json::Value;

use super::count_text::{parse_rating, parse_sold_count};
use super::page_value::{find_api_value, is_web_url, read_text};

pub const API_PART: &str = "SearchProductV5Query";
const SEARCH_URL: &str = "https://www.tokopedia.com/search";
const SOURCE: &str = "tokopedia";
const SOLD_LABEL: &str = "ri_product_credibility";
const PRODUCT_POINTERS: [&str; 2] = [
    "/0/data/searchProductV5/data/products",
    "/data/searchProductV5/data/products",
];

pub fn build_url(query: &str) -> Result<String> {
    Url::parse_with_params(SEARCH_URL, [("q", query)])
        .map(String::from)
        .map_err(|err| DomainError::InvalidInput(format!("The query makes a bad URL: {err}.")))
}

pub fn read_products(extracted: &Value) -> Result<Vec<ProductDraft>> {
    let response = find_api_value(extracted, API_PART)?;
    let products = PRODUCT_POINTERS
        .iter()
        .find_map(|pointer| response.pointer(pointer).and_then(Value::as_array));
    Ok(products
        .map(|items| items.iter().filter_map(build_product).collect())
        .unwrap_or_default())
}

fn build_product(item: &Value) -> Option<ProductDraft> {
    let title = read_text(item, "/name")?;
    let full_url = read_text(item, "/url").filter(|url| is_web_url(url))?;
    let source_url = full_url.split('?').next().unwrap_or(&full_url).to_string();
    Some(ProductDraft {
        source: SOURCE.to_string(),
        source_url,
        title,
        price: item.pointer("/price/number").and_then(Value::as_i64),
        currency: "IDR".to_string(),
        sold_count: find_sold_label(item).as_deref().and_then(parse_sold_count),
        rating: read_text(item, "/rating").as_deref().and_then(parse_rating),
        shop_name: read_text(item, "/shop/name"),
        image_url: read_text(item, "/mediaURL/image").filter(|url| is_web_url(url)),
        description: None,
        sales_rank: None,
        launched_at: None,
        stock: ProductStock::default(),
    })
}

fn find_sold_label(item: &Value) -> Option<String> {
    let labels = item.get("labelGroups")?.as_array()?;
    let label = labels
        .iter()
        .find(|label| label.get("position").and_then(Value::as_str) == Some(SOLD_LABEL))?;
    read_text(label, "/title")
}
