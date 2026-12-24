use chrono::{DateTime, Utc};
use kilat_core::domain::ad_list::Advertiser;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::{Ad, Product};
use kilat_core::domain::shop_list::ShopSummary;

const ZERO_DECIMAL_CURRENCIES: [&str; 6] = ["IDR", "JPY", "KRW", "VND", "CLP", "ISK"];
const CENTS_PER_UNIT: i64 = 100;

pub const SHOP_COLUMNS: [&str; 12] = [
    "name",
    "domain",
    "country",
    "currency",
    "niches",
    "age_days",
    "product_count",
    "launches_30d",
    "product_change_30d",
    "ad_count",
    "is_tracked",
    "updated_at",
];
pub const AD_COLUMNS: [&str; 12] = [
    "brand",
    "title",
    "source",
    "landing_domain",
    "countries",
    "version_count",
    "days_running",
    "started_at",
    "last_seen_at",
    "platforms",
    "call_to_action",
    "source_url",
];
pub const ADVERTISER_COLUMNS: [&str; 6] = [
    "brand",
    "ad_count",
    "video_count",
    "longest_days",
    "landing_domain",
    "last_seen_at",
];
pub const PRODUCT_COLUMNS: [&str; 11] = [
    "title",
    "shop_name",
    "source",
    "price",
    "currency",
    "sold_count",
    "rating",
    "sales_rank",
    "launched_at",
    "age_days",
    "source_url",
];

fn write_optional<T: ToString>(value: Option<T>) -> String {
    value.map(|inner| inner.to_string()).unwrap_or_default()
}

fn write_time(value: Option<DateTime<Utc>>) -> String {
    write_optional(value.map(|time| time.to_rfc3339()))
}

fn write_price(price: Option<i64>, currency: &str) -> String {
    if ZERO_DECIMAL_CURRENCIES.contains(&currency) {
        return write_optional(price);
    }
    write_optional(price.map(|amount| {
        let cents = (amount % CENTS_PER_UNIT).unsigned_abs();
        format!("{}.{cents:02}", amount / CENTS_PER_UNIT)
    }))
}

pub fn build_csv(
    columns: &[&str],
    rows: impl Iterator<Item = Vec<String>>,
) -> Result<String, DomainError> {
    let mut writer = csv::Writer::from_writer(Vec::new());
    let map_error = |err: csv::Error| {
        DomainError::Internal(anyhow::anyhow!("The CSV row did not write: {err}."))
    };
    writer.write_record(columns).map_err(map_error)?;
    for row in rows {
        writer.write_record(&row).map_err(map_error)?;
    }
    let bytes = writer
        .into_inner()
        .map_err(|err| DomainError::Internal(anyhow::anyhow!("The CSV did not finish: {err}.")))?;
    String::from_utf8(bytes)
        .map_err(|err| DomainError::Internal(anyhow::anyhow!("The CSV is not UTF-8: {err}.")))
}

pub fn build_shop_row(summary: &ShopSummary) -> Vec<String> {
    let details = &summary.shop.details;
    vec![
        details.name.clone(),
        details.domain.clone(),
        details.country.clone().unwrap_or_default(),
        details.currency.clone(),
        details.niches.join("; "),
        write_optional(summary.age_days),
        write_optional(details.product_count),
        summary.launch_count.to_string(),
        write_optional(summary.product_change),
        write_optional(summary.ad_count),
        summary.shop.is_tracked.to_string(),
        summary.shop.updated_at.to_rfc3339(),
    ]
}

pub fn build_ad_row(ad: &Ad) -> Vec<String> {
    let details = &ad.details;
    vec![
        details.brand.clone().unwrap_or_default(),
        details.title.clone(),
        details.source.clone(),
        ad.landing_domain.clone().unwrap_or_default(),
        details.countries.join("; "),
        ad.version_count.to_string(),
        write_optional(ad.days_running),
        write_time(details.started_at),
        write_time(ad.last_seen_at),
        details.platforms.join("; "),
        details.call_to_action.clone().unwrap_or_default(),
        details.source_url.clone(),
    ]
}

pub fn build_advertiser_row(advertiser: &Advertiser) -> Vec<String> {
    vec![
        advertiser.brand.clone(),
        advertiser.ad_count.to_string(),
        advertiser.video_count.to_string(),
        write_optional(advertiser.longest_days),
        advertiser.landing_domain.clone().unwrap_or_default(),
        advertiser.last_seen_at.to_rfc3339(),
    ]
}

pub fn build_product_row(product: &Product) -> Vec<String> {
    let details = &product.details;
    vec![
        details.title.clone(),
        details.shop_name.clone().unwrap_or_default(),
        details.source.clone(),
        write_price(details.price, &details.currency),
        details.currency.clone(),
        write_optional(details.sold_count),
        write_optional(details.rating),
        write_optional(details.sales_rank),
        write_time(details.launched_at),
        write_optional(product.age_days),
        details.source_url.clone(),
    ]
}

#[cfg(test)]
#[path = "csv_rows_tests.rs"]
mod tests;
