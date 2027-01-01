use std::cmp::Ordering;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use super::list_page::ListFilter;
use super::marketing::Product;
use super::product_fit::ProductFit;
use super::product_place::{is_fresh, ProductMove};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProductSort {
    #[default]
    Sold,
    Climbing,
    Place,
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
    pub hidden_shop: Option<Uuid>,
    pub niche_shops: Vec<Uuid>,
    pub late_currency: Option<String>,
    pub fit: Option<ProductFit>,
}

pub const NICHE_BEST_PLACES: i32 = 10;
const SHOP_PLACE_SOURCE: &str = "shopify";
const CLIMB_SORTS: [ProductSort; 3] = [
    ProductSort::Climbing,
    ProductSort::Place,
    ProductSort::Newest,
];

impl ProductSort {
    pub fn select_for(asked: Option<Self>, source: Option<&str>, hidden: &[String]) -> Self {
        let has_sales = source.map_or(hidden.is_empty(), |name| name != SHOP_PLACE_SOURCE);
        match asked {
            None | Some(Self::Sold) if !has_sales => Self::Climbing,
            None => Self::default(),
            Some(sort) => sort,
        }
    }

    pub fn list_steps(self) -> Vec<Self> {
        if self == Self::Climbing {
            return CLIMB_SORTS.to_vec();
        }
        vec![self]
    }

    pub fn is_row_match(self, product: &Product, now: DateTime<Utc>) -> bool {
        let is_recent = is_fresh(product.updated_at, now);
        match self {
            Self::Climbing => is_recent && product.place_move.is_some(),
            Self::Place => is_recent && product.details.sales_rank.is_some(),
            _ => true,
        }
    }
}

fn compare_moves(left: &Product, right: &Product) -> Ordering {
    let read_score = |row: &Product| row.place_move.map_or(0.0, ProductMove::get_score);
    read_score(right).total_cmp(&read_score(left))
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
            hidden_shop: None,
            niche_shops: Vec::new(),
            late_currency: None,
            fit: None,
        }
    }

    pub fn is_product_match(&self, product: &Product) -> bool {
        let details = &product.details;
        let currency = self.currency.as_deref();
        !product.colors.is_extra_color
            && !is_gift(&details.title, details.price)
            && !self.hidden_sources.contains(&details.source)
            && (self.hidden_shop.is_none() || self.hidden_shop != product.shop_id)
            && currency.is_none_or(|code| code == details.currency)
            && self.fit.as_ref().is_none_or(|fit| fit.is_match(product))
    }

    pub fn has_place_order(&self, used: ProductSort) -> bool {
        let is_best = matches!(
            self.sort,
            ProductSort::Sold | ProductSort::Climbing | ProductSort::Place
        );
        is_best && used != ProductSort::Climbing
    }

    pub fn is_niche_best(&self, product: &Product) -> bool {
        let place = product.details.sales_rank.unwrap_or_default();
        let is_near = product
            .shop_id
            .is_some_and(|id| self.niche_shops.contains(&id));
        is_near && (1..=NICHE_BEST_PLACES).contains(&place)
    }

    pub fn is_late(&self, product: &Product) -> bool {
        self.late_currency.as_ref() == Some(&product.details.currency)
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

pub fn select_sort(rows: &[&Product], sort: ProductSort, now: DateTime<Utc>) -> ProductSort {
    let steps = sort.list_steps();
    let has_rows = |step: &ProductSort| rows.iter().any(|row| step.is_row_match(row, now));
    steps.iter().copied().find(has_rows).unwrap_or(sort)
}

pub fn sort_products(rows: &mut [&Product], sort: ProductSort) {
    match sort {
        ProductSort::Sold => rows.sort_by_key(|row| {
            let place = row.details.sales_rank.unwrap_or(i32::MAX);
            (std::cmp::Reverse(row.details.sold_count), place)
        }),
        ProductSort::Climbing => rows.sort_by(|left, right| compare_moves(left, right)),
        ProductSort::Place => {
            rows.sort_by_key(|row| row.details.sales_rank.unwrap_or(i32::MAX));
        }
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
