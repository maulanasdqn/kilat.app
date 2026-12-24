use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::list_page::ListFilter;
use super::marketing::Product;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProductSort {
    #[default]
    Sold,
    Newest,
    PriceHigh,
    PriceLow,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProductFilter {
    pub list: ListFilter,
    pub sort: ProductSort,
    pub launched_after: Option<DateTime<Utc>>,
    pub currency: Option<String>,
    pub hidden_sources: Vec<String>,
}

const GIFT_WORDS: [&str; 2] = ["gift card", "free gift"];

pub fn is_gift(title: &str, price: Option<i64>) -> bool {
    let title = title.to_lowercase();
    price == Some(0) || GIFT_WORDS.iter().any(|words| title.contains(words))
}

impl ProductFilter {
    pub fn build_default(list: ListFilter) -> Self {
        Self {
            list,
            sort: ProductSort::default(),
            launched_after: None,
            currency: None,
            hidden_sources: Vec::new(),
        }
    }

    pub fn is_product_match(&self, product: &Product) -> bool {
        let details = &product.details;
        let currency = self.currency.as_deref();
        !is_gift(&details.title, details.price)
            && !self.hidden_sources.contains(&details.source)
            && currency.is_none_or(|code| code == details.currency)
    }

    pub fn is_launch_match(&self, launched_at: Option<DateTime<Utc>>) -> bool {
        match self.launched_after {
            None => true,
            Some(after) => launched_at.is_some_and(|launch| launch > after),
        }
    }
}

pub fn build_product_age(launched_at: Option<DateTime<Utc>>, now: DateTime<Utc>) -> Option<i64> {
    launched_at.map(|launch| (now - launch).num_days().max(0))
}

pub fn sort_products(rows: &mut [&Product], sort: ProductSort) {
    match sort {
        ProductSort::Sold => rows.sort_by_key(|row| std::cmp::Reverse(row.details.sold_count)),
        ProductSort::Newest => rows.sort_by_key(|row| std::cmp::Reverse(row.details.launched_at)),
        ProductSort::PriceHigh => rows.sort_by_key(|row| {
            let details = &row.details;
            (details.currency.clone(), std::cmp::Reverse(details.price))
        }),
        ProductSort::PriceLow => rows.sort_by_key(|row| {
            let details = &row.details;
            (details.currency.clone(), details.price.unwrap_or(i64::MAX))
        }),
    }
}

#[cfg(test)]
#[path = "product_list_tests.rs"]
mod tests;
