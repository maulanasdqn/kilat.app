use crate::api::brand_types::Brand;
use crate::api::early::add_zone;
use crate::api::idea_calls::IDEAS_PATH;
use crate::api::plan_calls::build_week_path;
use crate::route::Route;
use crate::views::ad_filter::is_market_wide;
use crate::views::ads;
use crate::views::brand_ads::build_brand_ads_path;
use crate::views::dashboard::WEEK_PATH;
use crate::views::list_address::ListStart;
use crate::views::list_query::ListQuery;
use crate::views::market::add_view;
use crate::views::market::build_market_view;
use crate::views::paged_list::build_list_path;
use crate::views::paged_list::build_source_view;
use crate::views::paged_list::ListRequest;
use crate::views::product_start::add_brand_view;
use crate::views::products;
use crate::views::results::build_first_path;

const FIRST_PAGE: i64 = 1;

fn build_query_path(base: &str, list: &ListQuery, start: &ListStart) -> String {
    let source = start.read_view(list);
    build_list_path(&ListRequest {
        base,
        view: &build_source_view(&source),
        search: &list.search,
        page: list.page.unwrap_or(FIRST_PAGE),
        extra: &start.read_extra(list),
    })
}

fn list_ads_paths(list: &ListQuery, market: &str) -> Vec<String> {
    let path = build_query_path(ads::ADS_PATH, list, &ads::START);
    if !is_market_wide(&ads::START.read_extra(list)) {
        return vec![path];
    }
    let mut paths = vec![add_view(&path, market)];
    if *list == ListQuery::default() {
        paths.push(build_brand_ads_path());
    }
    paths
}

fn build_products_path(list: &ListQuery, market: &str) -> String {
    let path = build_query_path(products::PRODUCTS_PATH, list, &products::START);
    add_view(&add_brand_view(&path, &list.search), market)
}

pub fn is_link_token(token: &str) -> bool {
    let is_plain = |letter: char| letter.is_ascii_alphanumeric() || "-_".contains(letter);
    !token.is_empty() && token.chars().all(is_plain)
}

pub fn list_early_paths(route: &Route, (brand, zone): (&Brand, &str)) -> Vec<String> {
    let market = build_market_view(&brand.countries);
    match route {
        Route::Dashboard {} => vec![WEEK_PATH.to_string()],
        Route::Ads { list } => list_ads_paths(list, &market),
        Route::Products { list } => vec![build_products_path(list, &market)],
        Route::AdPage { id } => vec![format!("/ads/{id}")],
        Route::ProductPage { id } => vec![format!("/products/{id}")],
        Route::Publish {} => vec![add_zone(&build_week_path(0), zone)],
        Route::WeekIdeas {} => vec![IDEAS_PATH.to_string()],
        Route::Results { list } => vec![add_zone(&build_first_path(list), zone)],
        _ => Vec::new(),
    }
}

#[cfg(test)]
#[path = "early_paths_tests.rs"]
mod tests;
