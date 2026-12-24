use dioxus::prelude::*;
use serde::de::DeserializeOwned;

use crate::api::ad_types::Ad;
use crate::api::ad_types::Advertiser;
use crate::api::brand_types::Brand;
use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::shop_types::ShopSummary;
use crate::api::types::JobPage;
use crate::api::types::Page;
use crate::api::types::Product;
use crate::api::types::Usage;
use crate::layout::ShowAccountButton;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::stat_card::ShowStatCard;
use crate::views::ad_list::ShowAdGrid;
use crate::views::format::format_bytes;
use crate::views::format::format_count;
use crate::views::home_parts::ShowHomeSection;
use crate::views::home_parts::ShowRecentJobs;
use crate::views::home_parts::ShowTopAdvertisers;
use crate::views::home_parts::ShowTopSellers;
use crate::views::home_search::ShowHomeSearch;
use crate::views::list_query::ListQuery;
use crate::views::load_state::build_stat_value;
use crate::views::load_state::ShowErrorCard;
use crate::views::market_list::use_market_page;
use crate::views::setup::is_setup_open;
use crate::views::setup::ShowSetupCard;
use crate::views::shop_card::ShowShopGrid;

type PageState<T> = Resource<Result<Page<T>, ApiError>>;

fn use_page<T: DeserializeOwned + 'static>(path: &'static str) -> PageState<T> {
    use_api(move || fetch_json::<Page<T>>(path))
}

fn get_total<T: Clone>(page: PageState<T>) -> String {
    build_stat_value(page.read().as_ref(), |found| {
        format_count(found.pagination.total)
    })
}

fn get_rows<T: Clone>(page: PageState<T>) -> Vec<T> {
    page.read()
        .clone()
        .and_then(Result::ok)
        .map(|found| found.data)
        .unwrap_or_default()
}

#[component]
pub fn ShowDashboard() -> Element {
    let is_team = use_session().is_team();
    let navigator = use_navigator();
    let brand = use_api(|| fetch_json::<Brand>("/brand"));
    let step = match &*brand.read() {
        Some(Ok(brand)) => Some(brand.details.step),
        _ => None,
    };
    use_effect(use_reactive!(|step| {
        if step.is_some_and(is_setup_open) {
            navigator.replace(Route::Welcome {});
        }
    }));
    rsx! {
        div { class: "flex items-center justify-between",
            h1 { class: "text-[28px] font-bold leading-9 tracking-tight text-foreground", "Home" }
            ShowAccountButton {}
        }
        if let Some(step) = step {
            ShowSetupCard { step }
        }
        ShowHomeBody { is_team }
    }
}

#[component]
fn ShowHomeBody(is_team: bool) -> Element {
    let shops = use_page::<ShopSummary>("/shops?sort=growth&per_page=3");
    let ads = use_market_page::<Ad>(|| "/ads?sort=running&per_page=4".to_string());
    let advertisers = use_market_page::<Advertiser>(|| "/advertisers?per_page=6".to_string());
    let products = use_market_page::<Product>(|| "/products?per_page=6".to_string());
    if let Some(Err(error)) = &*shops.read() {
        return rsx! { ShowErrorCard { error: error.clone() } };
    }
    rsx! {
        ShowHomeSearch {}
        div { class: "motion-stagger grid grid-cols-2 gap-4 xl:grid-cols-4",
            ShowStatCard { label: "Shops", value: get_total(shops), icon: IconName::Store, detail: "Shopify stores" }
            ShowStatCard { label: "Products", value: get_total(products), icon: IconName::ShoppingBag, detail: "Shopify, Tokopedia and Lazada" }
            ShowStatCard { label: "Ads", value: get_total(ads), icon: IconName::Megaphone, detail: "Meta and Google" }
            ShowStatCard { label: "Brands", value: get_total(advertisers), icon: IconName::Briefcase, detail: "They run ads" }
        }
        div { class: "mt-8 flex flex-col gap-8",
            ShowHomeSection { title: "Growing shops", detail: "The largest change in product count in the last 30 days.", to: Route::Shops { list: ListQuery::default() }, link_label: "All shops",
                ShowShopGrid { shops: get_rows(shops) }
            }
            ShowHomeSection { title: "Longest running ads", detail: "A long run is a good sign. The source shows no sales.", to: Route::Ads { list: ListQuery::default() }, link_label: "All ads",
                ShowAdGrid { ads: get_rows(ads) }
            }
            div { class: "grid grid-cols-1 gap-4 xl:grid-cols-3",
                ShowTopAdvertisers { advertisers: get_rows(advertisers) }
                ShowTopSellers { products: get_rows(products) }
                if is_team {
                    ShowTeamJobs {}
                }
            }
        }
    }
}

#[component]
fn ShowTeamJobs() -> Element {
    let usage = use_api(|| fetch_json::<Usage>("/usage"));
    let jobs = use_api(|| fetch_json::<JobPage>("/jobs?per_page=5"));
    let usage_text = build_stat_value(usage.read().as_ref(), |found| {
        format_bytes(found.total_bytes)
    });
    rsx! {
        ShowRecentJobs { page: jobs.read().clone().and_then(Result::ok), usage: usage_text }
    }
}
