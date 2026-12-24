use dioxus::prelude::*;
use serde::de::DeserializeOwned;

use crate::api::ad_types::Ad;
use crate::api::ad_types::Advertiser;
use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::client::ApiTarget;
use crate::api::session::use_api;
use crate::api::shop_types::ShopSummary;
use crate::api::types::JobPage;
use crate::api::types::Page;
use crate::api::types::Product;
use crate::api::types::Usage;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::page_header::ShowPageHeader;
use crate::ui::stat_card::ShowStatCard;
use crate::views::ad_list::ShowAdGrid;
use crate::views::format::format_bytes;
use crate::views::format::format_count;
use crate::views::home_parts::ShowHomeSection;
use crate::views::home_parts::ShowRecentJobs;
use crate::views::home_parts::ShowTopAdvertisers;
use crate::views::home_parts::ShowTopSellers;
use crate::views::home_search::ShowHomeSearch;
use crate::views::load_state::build_stat_value;
use crate::views::load_state::ShowErrorCard;
use crate::views::shop_card::ShowShopGrid;

type PageState<T> = Resource<Result<Page<T>, ApiError>>;

fn use_page<T: DeserializeOwned + 'static>(path: &'static str) -> PageState<T> {
    use_api(move |connection| {
        fetch_json::<Page<T>>(ApiTarget::build_tenant_target(connection, path))
    })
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

fn find_error<T>(state: Option<&Result<T, ApiError>>) -> Option<ApiError> {
    match state {
        Some(Err(error)) => Some(error.clone()),
        _ => None,
    }
}

#[component]
pub fn ShowDashboard() -> Element {
    let usage = use_api(|connection| {
        fetch_json::<Usage>(ApiTarget::build_tenant_target(connection, "/usage"))
    });
    let error = find_error(usage.read().as_ref());
    let usage_text = build_stat_value(usage.read().as_ref(), |found| {
        format_bytes(found.total_bytes)
    });
    rsx! {
        ShowPageHeader { title: "Home", description: "What sells now: growing shops, long-running ads and top products.",
            ShowHomeActions {}
        }
        if let Some(error) = error {
            ShowErrorCard { error }
        } else {
            ShowHomeBody { usage: usage_text }
        }
    }
}

#[component]
fn ShowHomeBody(usage: String) -> Element {
    let shops = use_page::<ShopSummary>("/shops?sort=growth&per_page=3");
    let ads = use_page::<Ad>("/ads?sort=running&per_page=4");
    let advertisers = use_page::<Advertiser>("/advertisers?per_page=6");
    let products = use_page::<Product>("/products?per_page=6");
    let jobs = use_api(|connection| {
        fetch_json::<JobPage>(ApiTarget::build_tenant_target(
            connection,
            "/jobs?per_page=5",
        ))
    });
    rsx! {
        ShowHomeSearch {}
        div { class: "motion-stagger grid grid-cols-2 gap-4 xl:grid-cols-4",
            ShowStatCard { label: "Shops", value: get_total(shops), icon: IconName::Store, detail: "Shopify stores" }
            ShowStatCard { label: "Products", value: get_total(products), icon: IconName::ShoppingBag, detail: "Shopify, Tokopedia and Lazada" }
            ShowStatCard { label: "Ads", value: get_total(ads), icon: IconName::Megaphone, detail: "Meta and Google" }
            ShowStatCard { label: "Advertisers", value: get_total(advertisers), icon: IconName::Briefcase, detail: "Brands that run ads" }
        }
        div { class: "mt-8 flex flex-col gap-8",
            ShowHomeSection { title: "Growing shops", detail: "The largest change in product count in the last 30 days.", to: Route::Shops {}, link_label: "All shops",
                ShowShopGrid { shops: get_rows(shops) }
            }
            ShowHomeSection { title: "Longest running ads", detail: "A long run is a good sign. The source shows no sales.", to: Route::Ads {}, link_label: "All ads",
                ShowAdGrid { ads: get_rows(ads) }
            }
            div { class: "grid grid-cols-1 gap-4 xl:grid-cols-3",
                ShowTopAdvertisers { advertisers: get_rows(advertisers) }
                ShowTopSellers { products: get_rows(products) }
                ShowRecentJobs { page: jobs.read().clone().and_then(Result::ok), usage }
            }
        }
    }
}

#[component]
fn ShowHomeActions() -> Element {
    let link = "inline-flex h-8 items-center gap-1.5 rounded-md px-3 text-sm font-medium transition-colors";
    rsx! {
        Link { to: Route::Playground {}, class: "{link} border border-border hover:bg-muted",
            ShowIcon { name: IconName::Flask, class: "size-3.5" }
            "Playground"
        }
        Link { to: Route::Collect {}, class: "{link} bg-primary text-primary-foreground hover:bg-primary/85",
            ShowIcon { name: IconName::Play, class: "size-3.5 fill-current" }
            "Collect"
        }
    }
}
