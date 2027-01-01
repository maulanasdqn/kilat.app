use chrono::{Duration, Utc};

use crate::domain::list_page::{ItemPage, ListFilter};
use crate::domain::marketing::Product;
use crate::domain::product_list::is_gift;
use crate::domain::shop::Shop;
use crate::domain::shop_list::{ProductCard, ShopFilter, ShopProductSort, ShopSort, ShopSummary};

const LAUNCH_WINDOW_DAYS: i64 = 30;
const TOP_PRODUCT_LIMIT: usize = 4;
const READ_LIMIT: usize = 250;

fn build_card(product: &Product) -> ProductCard {
    let details = &product.details;
    ProductCard {
        id: product.id,
        title: details.title.clone(),
        price: details.price,
        currency: details.currency.clone(),
        image_url: details.image_url.clone(),
        image_key: product.image_key.clone(),
        source_url: details.source_url.clone(),
        sales_rank: details.sales_rank,
        launched_at: details.launched_at,
    }
}

pub fn sort_shop_products(products: &mut [&Product], sort: ShopProductSort) {
    match sort {
        ShopProductSort::Rank | ShopProductSort::Lower => {
            products.sort_by_key(|row| row.details.sales_rank.unwrap_or(i32::MAX));
        }
        ShopProductSort::Open => products.sort_by_key(|row| {
            let place = row.details.sales_rank.unwrap_or(i32::MAX);
            (!row.details.is_open(), place)
        }),
        ShopProductSort::Newest => {
            products.sort_by_key(|row| std::cmp::Reverse(row.details.launched_at));
        }
        ShopProductSort::PriceHigh => {
            products.sort_by_key(|row| std::cmp::Reverse(row.details.price));
        }
        ShopProductSort::PriceLow => {
            products.sort_by_key(|row| row.details.price);
        }
    }
}

pub fn build_summary(shop: &Shop, products: &[Product]) -> ShopSummary {
    let mut owned: Vec<&Product> = products
        .iter()
        .filter(|row| row.shop_id == Some(shop.id))
        .collect();
    let since = Utc::now() - Duration::days(LAUNCH_WINDOW_DAYS);
    let launch_count = owned
        .iter()
        .filter(|row| row.details.launched_at.is_some_and(|time| time > since))
        .count();
    let ranked_count = owned
        .iter()
        .filter(|row| row.details.sales_rank.is_some())
        .count();
    sort_shop_products(&mut owned, ShopProductSort::Rank);
    ShopSummary {
        shop: shop.clone(),
        launch_count: i64::try_from(launch_count).unwrap_or(i64::MAX),
        ranked_count: i64::try_from(ranked_count).unwrap_or(i64::MAX),
        product_change: None,
        ad_count: None,
        age_days: shop
            .details
            .opened_at
            .filter(|_| owned.len() < READ_LIMIT)
            .map(|time| (Utc::now() - time).num_days()),
        top_products: owned
            .into_iter()
            .filter(|row| !row.colors.is_extra_color)
            .filter(|row| !is_gift(&row.details.title, row.details.price))
            .take(TOP_PRODUCT_LIMIT)
            .map(build_card)
            .collect(),
    }
}

pub fn is_shop_match(shop: &Shop, filter: &ShopFilter) -> bool {
    let details = &shop.details;
    let is_country_match = filter
        .country
        .as_deref()
        .is_none_or(|country| details.country.as_deref() == Some(country));
    let is_niche_match = filter
        .niche
        .as_ref()
        .is_none_or(|niche| details.niches.contains(niche));
    let is_open_match = filter
        .opened_after
        .is_none_or(|after| details.opened_at.is_some_and(|time| time > after));
    let is_tracked_match = !filter.is_tracked_only || shop.is_tracked;
    let texts = [Some(details.name.as_str()), Some(details.domain.as_str())];
    let labels = format!(
        "{} {} {}",
        details.name,
        details.description.as_deref().unwrap_or_default(),
        details.niches.join(" ")
    );
    let is_fit_match = filter
        .fit
        .as_ref()
        .is_none_or(|matcher| matcher.find_match(&labels).is_some());
    is_country_match
        && !filter.hidden_domains.contains(&details.domain)
        && is_fit_match
        && is_niche_match
        && is_open_match
        && is_tracked_match
        && (filter.list.is_text_match(&texts) || filter.list.is_niche_match(&details.niches))
}

pub fn sort_summaries(summaries: &mut [ShopSummary], sort: ShopSort) {
    match sort {
        ShopSort::Recent => summaries.sort_by_key(|row| std::cmp::Reverse(row.shop.updated_at)),
        ShopSort::Products => {
            summaries.sort_by_key(|row| std::cmp::Reverse(row.shop.details.product_count));
        }
        ShopSort::Launches => summaries.sort_by_key(|row| std::cmp::Reverse(row.launch_count)),
        ShopSort::Growth => summaries.sort_by_key(|row| std::cmp::Reverse(row.product_change)),
        ShopSort::Ads => summaries.sort_by_key(|row| std::cmp::Reverse(row.ad_count)),
        ShopSort::Newest => {
            summaries.sort_by_key(|row| std::cmp::Reverse(row.shop.details.opened_at));
        }
    }
}

pub fn build_item_page<T: Clone>(rows: &[T], list: &ListFilter) -> ItemPage<T> {
    let skip = usize::try_from(list.offset()).unwrap_or(0);
    let take = usize::try_from(list.per_page).unwrap_or(0);
    ItemPage {
        items: rows.iter().skip(skip).take(take).cloned().collect(),
        total: i64::try_from(rows.len()).unwrap_or(i64::MAX),
    }
}
