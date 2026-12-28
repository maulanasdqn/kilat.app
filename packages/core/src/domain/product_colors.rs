use std::cmp::Reverse;
use std::collections::BTreeMap;

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::marketing::Product;
use super::product_list::is_gift;
use super::text_fold::build_search_text;

const FRESH_DAYS: i64 = 7;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct ProductColors {
    pub is_extra_color: bool,
    pub color_count: Option<i64>,
    pub from_price: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ColorRow {
    pub id: Uuid,
    pub title: String,
    pub price: Option<i64>,
    pub currency: String,
    #[serde(default)]
    pub sales_rank: Option<i32>,
    #[serde(default)]
    pub sold_count: Option<i64>,
    #[serde(default)]
    pub is_sold_out: bool,
    #[serde(flatten)]
    pub colors: ProductColors,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ColorChange {
    pub id: Uuid,
    #[serde(flatten)]
    pub colors: ProductColors,
}

impl ColorRow {
    fn build_key(&self) -> (String, String) {
        let title = build_search_text(&[Some(&self.title)]);
        (title, self.currency.clone())
    }
}

impl From<&Product> for ColorRow {
    fn from(product: &Product) -> Self {
        let details = &product.details;
        Self {
            id: product.id,
            title: details.title.clone(),
            price: details.price,
            currency: details.currency.clone(),
            sales_rank: details.sales_rank,
            sold_count: details.sold_count,
            is_sold_out: details.stock.is_sold_out,
            colors: product.colors,
            created_at: product.created_at,
            updated_at: product.updated_at,
        }
    }
}

pub fn get_first_fresh(newest: DateTime<Utc>) -> DateTime<Utc> {
    newest - Duration::days(FRESH_DAYS)
}

fn find_from_price(rows: &[&ColorRow]) -> Option<i64> {
    let prices: Vec<i64> = rows.iter().filter_map(|row| row.price).collect();
    let lowest = prices.iter().min().copied()?;
    let highest = prices.iter().max().copied()?;
    (lowest < highest).then_some(lowest)
}

fn build_group(rows: &[&ColorRow]) -> Vec<ColorChange> {
    let newest = rows.iter().map(|row| row.updated_at).max();
    let first_fresh = newest.map(get_first_fresh);
    let is_fresh = |row: &&&ColorRow| first_fresh.is_some_and(|start| row.updated_at > start);
    let fresh: Vec<&ColorRow> = rows.iter().filter(is_fresh).copied().collect();
    let first = fresh.iter().min_by_key(|row| {
        let place = row.sales_rank.unwrap_or(i32::MAX);
        let sold = Reverse(row.sold_count);
        (row.is_sold_out, place, sold, row.created_at, row.id)
    });
    let first_id = first.map(|row| row.id);
    let count = i64::try_from(fresh.len()).unwrap_or(i64::MAX);
    let shown = ProductColors {
        is_extra_color: false,
        color_count: Some(count).filter(|total| *total > 1),
        from_price: find_from_price(&fresh),
    };
    let hidden = ProductColors {
        is_extra_color: true,
        ..ProductColors::default()
    };
    let build = |row: &&ColorRow| ColorChange {
        id: row.id,
        colors: if Some(row.id) == first_id {
            shown
        } else {
            hidden
        },
    };
    rows.iter().map(build).collect()
}

pub fn list_color_changes(rows: &[ColorRow]) -> Vec<ColorChange> {
    let mut groups: BTreeMap<(String, String), Vec<&ColorRow>> = BTreeMap::new();
    for row in rows.iter().filter(|row| !is_gift(&row.title, row.price)) {
        groups.entry(row.build_key()).or_default().push(row);
    }
    let mut changes: Vec<ColorChange> =
        groups.values().flat_map(|rows| build_group(rows)).collect();
    changes.retain(|change| {
        let old = rows.iter().find(|row| row.id == change.id);
        old.is_some_and(|row| row.colors != change.colors)
    });
    changes
}

#[cfg(test)]
#[path = "product_colors_tests.rs"]
mod tests;
