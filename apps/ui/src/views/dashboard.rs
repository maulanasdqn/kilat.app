use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::client::ApiTarget;
use crate::api::session::use_api;
use crate::api::types::Ad;
use crate::api::types::JobPage;
use crate::api::types::Product;
use crate::api::types::Usage;
use crate::route::Route;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::stat_card::StatCard;
use crate::views::format::format_bytes;
use crate::views::format::format_count;
use crate::views::format::format_optional_count;
use crate::views::format::format_source;
use crate::views::format::format_time;
use crate::views::job_row::JobStatusBadge;
use crate::views::load_state::build_stat_value;
use crate::views::load_state::ErrorCard;

const TOP_SELLER_COUNT: usize = 6;

fn find_error<T>(state: Option<&Result<T, ApiError>>) -> Option<ApiError> {
    match state {
        Some(Err(error)) => Some(error.clone()),
        _ => None,
    }
}

fn list_top_sellers(products: &[Product]) -> Vec<Product> {
    let mut sorted = products.to_vec();
    sorted.sort_by_key(|product| std::cmp::Reverse(product.sold_count.unwrap_or(0)));
    sorted.truncate(TOP_SELLER_COUNT);
    sorted
}

#[component]
pub fn Dashboard() -> Element {
    let products = use_api(|connection| {
        fetch_json::<Vec<Product>>(ApiTarget::build_tenant_target(
            connection,
            "/products?limit=200",
        ))
    });
    let ads = use_api(|connection| {
        fetch_json::<Vec<Ad>>(ApiTarget::build_tenant_target(connection, "/ads?limit=200"))
    });
    let jobs = use_api(|connection| {
        fetch_json::<JobPage>(ApiTarget::build_tenant_target(
            connection,
            "/jobs?per_page=6",
        ))
    });
    let usage = use_api(|connection| {
        fetch_json::<Usage>(ApiTarget::build_tenant_target(connection, "/usage"))
    });
    let error = find_error(usage.read().as_ref());
    rsx! {
        PageHeader { title: "Overview", description: "What kilat collected for this API key.",
            OverviewActions {}
        }
        if let Some(error) = error {
            ErrorCard { error }
        } else {
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4",
                StatCard { label: "Products", value: build_stat_value(products.read().as_ref(), |list| format_count(list.len() as i64)), icon: IconName::ShoppingBag, detail: "Tokopedia and Lazada" }
                StatCard { label: "Ads", value: build_stat_value(ads.read().as_ref(), |list| format_count(list.len() as i64)), icon: IconName::Megaphone, detail: "Meta and Google" }
                StatCard { label: "Jobs", value: build_stat_value(jobs.read().as_ref(), |page| format_count(page.pagination.total)), icon: IconName::ListChecks, detail: "All time" }
                StatCard { label: "Data this month", value: build_stat_value(usage.read().as_ref(), |found| format_bytes(found.total_bytes)), icon: IconName::Activity, detail: "Page bytes that the browser loaded" }
            }
            div { class: "grid grid-cols-1 gap-4 xl:grid-cols-5",
                TopSellers { products: list_top_sellers(&products.read().clone().and_then(Result::ok).unwrap_or_default()) }
                RecentJobs { page: jobs.read().clone().and_then(Result::ok) }
            }
        }
    }
}

#[component]
fn OverviewActions() -> Element {
    let link = "inline-flex h-8 items-center gap-1.5 rounded-md px-3 text-sm font-medium transition-colors";
    rsx! {
        Link { to: Route::Playground {}, class: "{link} border border-border hover:bg-muted",
            Icon { name: IconName::Flask, class: "size-3.5" }
            "Playground"
        }
        Link { to: Route::Collect {}, class: "{link} bg-primary text-primary-foreground hover:bg-primary/85",
            Icon { name: IconName::Play, class: "size-3.5 fill-current" }
            "Collect"
        }
    }
}

#[component]
fn TopSellers(products: Vec<Product>) -> Element {
    rsx! {
        Card { class: "xl:col-span-3",
            CardHeader {
                h3 { class: "font-semibold", "Top sellers" }
                Link { to: Route::Products {}, class: "inline-flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground",
                    "All products"
                    Icon { name: IconName::ArrowRight, class: "size-3.5" }
                }
            }
            CardContent { class: "space-y-1",
                if products.is_empty() {
                    p { class: "py-6 text-center text-sm text-muted-foreground", "No products yet." }
                }
                for product in products {
                    a { key: "{product.id}", href: "{product.source_url}", target: "_blank", rel: "noopener noreferrer", class: "flex items-center gap-3 rounded-md p-2.5 transition-colors hover:bg-muted",
                        span { class: "w-16 shrink-0 text-xs text-muted-foreground", "{format_source(&product.source)}" }
                        p { class: "min-w-0 flex-1 truncate text-sm text-foreground", "{product.title}" }
                        span { class: "shrink-0 text-sm tabular-nums text-foreground", "{format_optional_count(product.sold_count)} sold" }
                    }
                }
            }
        }
    }
}

#[component]
fn RecentJobs(page: Option<JobPage>) -> Element {
    let jobs = page.map(|found| found.data).unwrap_or_default();
    rsx! {
        Card { class: "xl:col-span-2",
            CardHeader {
                h3 { class: "font-semibold", "Recent jobs" }
                Link { to: Route::Jobs {}, class: "inline-flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground",
                    "All jobs"
                    Icon { name: IconName::ArrowRight, class: "size-3.5" }
                }
            }
            CardContent { class: "space-y-1",
                for job in jobs {
                    Link { key: "{job.id}", to: Route::JobDetail { id: job.id.clone() }, class: "flex items-center gap-3 rounded-md p-2.5 transition-colors hover:bg-muted",
                        div { class: "min-w-0 flex-1",
                            p { class: "truncate text-sm text-foreground", "{job.request.url}" }
                            p { class: "text-xs text-muted-foreground", "{format_time(&job.created_at)}" }
                        }
                        JobStatusBadge { status: job.status.clone() }
                    }
                }
            }
        }
    }
}
