use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::ad_list::build_landing_domain;
use super::marketing::{Ad, Product, ProductSnapshot};
use super::product_place::RecentPlaces;
use super::product_stock::ProductStock;

const RECENT_DAYS: i64 = 30;
const PRODUCT_PATH: &str = "/products/";
const PATH_ENDS: [char; 2] = ['?', '#'];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct OldPrice {
    pub price: i64,
    pub until: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct RecentSales {
    pub count: i64,
    pub since: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ProductDetail {
    #[serde(flatten)]
    pub product: Product,
    pub old_price: Option<OldPrice>,
    pub recent_sales: Option<RecentSales>,
    pub recent_places: Option<RecentPlaces>,
    pub shop_product_count: Option<i64>,
    pub ad_count: i64,
    pub longest_ad_days: Option<i64>,
    pub other_colors: Vec<Product>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductLink {
    pub product_id: Uuid,
    pub domain: String,
    pub path: String,
}

pub fn find_old_price(
    (price, stock): (Option<i64>, ProductStock),
    snapshots: &[ProductSnapshot],
) -> Option<OldPrice> {
    let price = price?;
    let is_other = |row: &&ProductSnapshot| {
        let is_known = row.price.is_some_and(|old| old != price);
        let is_moved = match (row.lowest_price, stock.lowest_price) {
            (Some(old), Some(new)) => old != new,
            _ => !stock.has_more_prices,
        };
        is_known && is_moved
    };
    let last = snapshots.iter().rev().find(is_other)?;
    Some(OldPrice {
        price: last.price?,
        until: last.captured_at,
    })
}

pub fn find_recent_sales(snapshots: &[ProductSnapshot], now: DateTime<Utc>) -> Option<RecentSales> {
    let start = now - Duration::days(RECENT_DAYS);
    let known: Vec<(i64, DateTime<Utc>)> = snapshots
        .iter()
        .filter(|row| row.captured_at >= start)
        .filter_map(|row| Some((row.sold_count?, row.captured_at)))
        .collect();
    let (first, since) = *known.first()?;
    let (last, _) = *known.last()?;
    let count = last - first;
    (count > 0).then_some(RecentSales { count, since })
}

fn find_product_path(url: &str) -> Option<String> {
    let lowered = url.trim().to_lowercase();
    let bare = lowered.split(PATH_ENDS).next()?;
    let (_, address) = bare.split_once("://")?;
    let path = &address[address.find('/')?..];
    let short = path
        .rfind(PRODUCT_PATH)
        .map_or(path, |start| &path[start..]);
    let clean = short.trim_end_matches('/');
    (!clean.is_empty()).then(|| clean.to_string())
}

pub fn find_ad_product_path(ad: &Ad) -> Option<String> {
    let path = find_product_path(ad.details.landing_url.as_deref()?)?;
    path.starts_with(PRODUCT_PATH).then_some(path)
}

pub fn find_ad_product(ad: &Ad, products: Vec<Product>) -> Option<Product> {
    let landing = ad.details.landing_url.as_deref();
    let is_match =
        |product: &Product| build_product_link(product).is_some_and(|link| link.is_match(landing));
    products.into_iter().find(is_match)
}

pub fn build_product_link(product: &Product) -> Option<ProductLink> {
    let url = &product.details.source_url;
    Some(ProductLink {
        product_id: product.id,
        domain: build_landing_domain(url)?,
        path: find_product_path(url)?,
    })
}

impl ProductLink {
    pub fn is_match(&self, landing_url: Option<&str>) -> bool {
        landing_url.is_some_and(|url| {
            build_landing_domain(url).as_deref() == Some(self.domain.as_str())
                && find_product_path(url).as_deref() == Some(self.path.as_str())
        })
    }
}

#[cfg(test)]
#[path = "product_change_tests.rs"]
mod tests;
