use dioxus::prelude::*;
use serde_json::Value;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::page_counts::PageCounts;
use crate::api::session::use_api;
use crate::api::types::JobPage;
use crate::api::types::Page;
use crate::api::types::Usage;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::stat_card::ShowStatCard;
use crate::views::format::format_bytes;
use crate::views::format::format_count;
use crate::views::home_parts::ShowRecentJobs;
use crate::views::load_state::build_stat_value;

type PageState = Resource<Result<Page<Value>, ApiError>>;

fn use_total(path: &'static str) -> PageState {
    use_api(move || fetch_json::<Page<Value>>(path))
}

fn get_total(page: PageState) -> String {
    build_stat_value(page.read().as_ref(), |found| {
        format_count(found.meta.total_count())
    })
}

#[component]
pub fn ShowTeamHome() -> Element {
    let shops = use_total("/shops?per_page=1");
    let products = use_total("/products?per_page=1");
    let ads = use_total("/ads?per_page=1");
    let brands = use_total("/advertisers?per_page=1");
    let usage = use_api(|| fetch_json::<Usage>("/usage"));
    let jobs = use_api(|| fetch_json::<JobPage>("/jobs?per_page=5"));
    let usage_text = build_stat_value(usage.read().as_ref(), |found| {
        format_bytes(found.total_bytes)
    });
    rsx! {
        section { class: "flex flex-col gap-4 border-t border-border pt-6",
            h2 { class: "text-base font-semibold text-muted-foreground", "Only our team sees this" }
            Link { to: Route::Customers { month: String::new() }, class: "flex min-h-14 items-center justify-between gap-4 rounded-lg bg-muted px-4 text-base font-semibold text-foreground hover:bg-muted/80",
                "New customers"
                ShowIcon { name: IconName::ChevronRight, class: "size-5" }
            }
            div { class: "grid grid-cols-2 gap-4 xl:grid-cols-4",
                ShowStatCard { label: "Shops", value: get_total(shops), icon: IconName::Store }
                ShowStatCard { label: "Products", value: get_total(products), icon: IconName::ShoppingBag }
                ShowStatCard { label: "Ads", value: get_total(ads), icon: IconName::Megaphone }
                ShowStatCard { label: "Brands", value: get_total(brands), icon: IconName::Briefcase }
            }
            ShowRecentJobs { page: jobs.read().clone().and_then(Result::ok), usage: usage_text }
        }
    }
}
