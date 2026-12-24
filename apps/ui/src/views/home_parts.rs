use dioxus::prelude::*;

use crate::api::ad_types::Advertiser;
use crate::api::types::JobPage;
use crate::api::types::Product;
use crate::route::Route;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::views::ads::build_brand_route;
use crate::views::format::format_noun_count;
use crate::views::format::format_sold_total;
use crate::views::format::format_source;
use crate::views::format::format_time;
use crate::views::job_row::JobStatusBadge;
use crate::views::list_query::ListQuery;

const MORE_LINK: &str =
    "inline-flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground";
const ROW: &str = "flex items-center gap-3 rounded-md p-2.5 transition-colors hover:bg-muted";
const EMPTY: &str = "py-6 text-center text-sm text-muted-foreground";

#[component]
pub fn HomeSection(
    title: String,
    detail: String,
    to: Route,
    link_label: String,
    children: Element,
) -> Element {
    rsx! {
        section { class: "flex flex-col gap-3",
            div { class: "flex items-end justify-between gap-3",
                div {
                    h2 { class: "text-base font-semibold text-foreground", "{title}" }
                    p { class: "text-xs text-muted-foreground", "{detail}" }
                }
                Link { to, class: MORE_LINK,
                    "{link_label}"
                    Icon { name: IconName::ArrowRight, class: "size-3.5" }
                }
            }
            {children}
        }
    }
}

#[component]
fn ListCard(title: String, to: Route, link_label: String, children: Element) -> Element {
    rsx! {
        Card {
            CardHeader {
                h3 { class: "font-semibold", "{title}" }
                Link { to, class: MORE_LINK,
                    "{link_label}"
                    Icon { name: IconName::ArrowRight, class: "size-3.5" }
                }
            }
            CardContent { class: "motion-stagger space-y-1", {children} }
        }
    }
}

#[component]
pub fn TopAdvertisers(advertisers: Vec<Advertiser>) -> Element {
    rsx! {
        ListCard { title: "Top advertisers", to: Route::Advertisers { list: ListQuery::default() }, link_label: "All advertisers",
            if advertisers.is_empty() {
                p { class: EMPTY, "No advertisers yet." }
            }
            for advertiser in advertisers {
                Link { key: "{advertiser.brand}", to: build_brand_route(&advertiser.brand), class: ROW,
                    p { class: "min-w-0 flex-1 truncate text-sm text-foreground", "{advertiser.brand}" }
                    span { class: "shrink-0 text-xs text-muted-foreground", "{format_noun_count(advertiser.ad_count, \"ad\")}" }
                    if let Some(days) = advertiser.longest_days {
                        span { class: "w-16 shrink-0 text-right text-xs tabular-nums text-foreground", "{days} d" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn TopSellers(products: Vec<Product>) -> Element {
    rsx! {
        ListCard { title: "Top sellers", to: Route::Products { list: ListQuery::default() }, link_label: "All products",
            if products.is_empty() {
                p { class: EMPTY, "No products yet." }
            }
            for product in products {
                a { key: "{product.id}", href: "{product.source_url}", target: "_blank", rel: "noopener noreferrer", class: ROW,
                    span { class: "w-16 shrink-0 text-xs text-muted-foreground", "{format_source(&product.source)}" }
                    p { class: "min-w-0 flex-1 truncate text-sm text-foreground", "{product.title}" }
                    span { class: "shrink-0 text-xs tabular-nums text-foreground", "{format_sold_total(product.sold_count)}" }
                }
            }
        }
    }
}

#[component]
pub fn RecentJobs(page: Option<JobPage>, usage: String) -> Element {
    let jobs = page.map(|found| found.data).unwrap_or_default();
    rsx! {
        ListCard { title: "Recent jobs", to: Route::Jobs {}, link_label: "All jobs",
            p { class: "px-2.5 pb-1 text-xs text-muted-foreground", "Data this month: {usage}" }
            for job in jobs {
                Link { key: "{job.id}", to: Route::JobDetail { id: job.id.clone() }, class: ROW,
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
