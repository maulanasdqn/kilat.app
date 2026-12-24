use dioxus::prelude::*;

use crate::api::ad_types::Advertiser;
use crate::route::Route;
use crate::ui::card::Card;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::pager::Pager;
use crate::views::ads::build_brand_route;
use crate::views::export_button::build_export_path;
use crate::views::export_button::ExportButton;
use crate::views::format::format_date;
use crate::views::format::format_noun_count;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::use_list_scroll;
use crate::views::list_address::ListStart;
use crate::views::list_loader::use_viewed_list;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ErrorText;
use crate::views::load_state::LoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::build_sort_view;
use crate::views::paged_list::ListToolbar;

const ADVERTISERS_PATH: &str = "/advertisers";
const DEFAULT_SORT: &str = "ads";
const SORT_FILTERS: [(&str, &str); 3] = [
    ("ads", "Most ads"),
    ("running", "Longest running"),
    ("recent", "Recent"),
];
const HEAD: &str =
    "p-3 text-left text-xs font-medium uppercase tracking-wide text-muted-foreground";

#[component]
pub fn Advertisers(list: ListQuery) -> Element {
    let controls = use_address_controls(
        &list,
        ListStart {
            view: DEFAULT_SORT,
            extra: "",
            build_route: |list| Route::Advertisers { list },
        },
    );
    let advertisers =
        use_viewed_list::<Advertiser>(ADVERTISERS_PATH.to_string(), build_sort_view, controls);
    use_list_scroll(advertisers.read().is_some());
    let is_loading = matches!(advertisers.state()(), UseResourceState::Pending);
    rsx! {
        PageHeader { title: "Advertisers", description: "Brands that run ads, with the number of ads that we read.",
            ExportButton { path: build_export_path(ADVERTISERS_PATH, build_sort_view, &controls), name: "advertisers" }
        }
        Card { class: "overflow-hidden",
            ListToolbar { options: build_options(&SORT_FILTERS), controls, placeholder: "Search by brand", is_loading }
            match &*advertisers.read() {
                None => rsx! { LoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    EmptyState { icon: IconName::Briefcase, title: "No advertisers", description: "Change the search." }
                },
                Some(Ok(page)) => rsx! {
                    AdvertiserTable { key: "{page.pagination.page}", advertisers: page.data.clone() }
                    Pager { pagination: page.pagination.clone(), noun: "advertisers", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}

#[component]
fn AdvertiserTable(advertisers: Vec<Advertiser>) -> Element {
    rsx! {
        div { class: "overflow-x-auto",
            table { class: "w-full text-sm",
                thead {
                    tr { class: "border-b border-border bg-muted/30",
                        th { class: HEAD, "Brand" }
                        th { class: "{HEAD} text-right", "Ads" }
                        th { class: "{HEAD} text-right", "Videos" }
                        th { class: "{HEAD} text-right", "Longest running" }
                        th { class: "{HEAD} hidden md:table-cell", "Domain" }
                        th { class: "{HEAD} hidden text-right lg:table-cell", "Last seen" }
                    }
                }
                tbody { class: "motion-stagger",
                    for advertiser in advertisers {
                        AdvertiserRow { key: "{advertiser.brand}", advertiser }
                    }
                }
            }
        }
    }
}

#[component]
fn AdvertiserRow(advertiser: Advertiser) -> Element {
    let days = advertiser
        .longest_days
        .map_or_else(|| "-".to_string(), |count| format_noun_count(count, "day"));
    rsx! {
        tr { class: "border-b border-border transition-colors last:border-0 hover:bg-muted/40",
            td { class: "p-3 font-medium text-foreground", Link { to: build_brand_route(&advertiser.brand), class: "inline-flex min-h-8 items-center hover:underline", "{advertiser.brand}" } }
            td { class: "p-3 text-right tabular-nums", "{advertiser.ad_count}" }
            td { class: "p-3 text-right tabular-nums text-muted-foreground", "{advertiser.video_count}" }
            td { class: "p-3 text-right tabular-nums", "{days}" }
            td { class: "hidden p-3 md:table-cell",
                DomainCell { domain: advertiser.landing_domain.clone(), shop_id: advertiser.shop_id.clone() }
            }
            td { class: "hidden p-3 text-right text-xs text-muted-foreground lg:table-cell", {format_date(&advertiser.last_seen_at).unwrap_or_default()} }
        }
    }
}

#[component]
fn DomainCell(domain: Option<String>, shop_id: Option<String>) -> Element {
    let Some(name) = domain else {
        return rsx! { span { class: "text-muted-foreground", "-" } };
    };
    rsx! {
        div { class: "flex items-center gap-2",
            a { class: "cursor-pointer text-muted-foreground hover:text-primary", href: "https://{name}", target: "_blank", rel: "noopener noreferrer", "{name}" }
            if let Some(id) = shop_id {
                Link { to: Route::ShopDetail { id }, class: "inline-flex items-center gap-1 text-xs text-primary hover:underline",
                    Icon { name: IconName::Store, class: "size-3" }
                    "Shop"
                }
            }
        }
    }
}
