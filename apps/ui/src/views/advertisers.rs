use dioxus::prelude::*;

use crate::api::ad_types::Advertiser;
use crate::route::Route;
use crate::ui::card::ShowCard;
use crate::ui::empty_state::ShowEmptyState;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::pager::ShowPager;
use crate::views::explorer_tabs::ShowExplorerHeader;
use crate::views::export_button::ShowExportButton;
use crate::views::format::format_time;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::use_filter_controls;
use crate::views::paged_list::use_keyed_list;
use crate::views::paged_list::ShowListToolbar;

const ADVERTISERS_PATH: &str = "/advertisers";
const SORT_KEY: &str = "sort";
const DEFAULT_SORT: &str = "ads";
const SORT_FILTERS: [(&str, &str); 3] = [
    ("ads", "Most ads"),
    ("running", "Longest running"),
    ("recent", "Recent"),
];
const HEAD: &str =
    "p-3 text-left text-xs font-medium uppercase tracking-wide text-muted-foreground";

#[component]
pub fn ShowAdvertisers() -> Element {
    let controls = use_filter_controls(DEFAULT_SORT);
    let advertisers =
        use_keyed_list::<Advertiser>(ADVERTISERS_PATH.to_string(), SORT_KEY, controls);
    let is_loading = matches!(advertisers.state()(), UseResourceState::Pending);
    rsx! {
        ShowExplorerHeader {
            ShowExportButton { base: ADVERTISERS_PATH, filter_key: SORT_KEY, controls, name: "advertisers" }
        }
        ShowCard { class: "overflow-hidden",
            ShowListToolbar { options: build_options(&SORT_FILTERS), controls, placeholder: "Search by brand", is_loading }
            match &*advertisers.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ShowErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    ShowEmptyState { icon: IconName::Briefcase, title: "No advertisers", description: "Collect ads on the Collect page." }
                },
                Some(Ok(page)) => rsx! {
                    ShowAdvertiserTable { key: "{page.pagination.page}", advertisers: page.data.clone() }
                    ShowPager { pagination: page.pagination.clone(), noun: "advertisers", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}

#[component]
fn ShowAdvertiserTable(advertisers: Vec<Advertiser>) -> Element {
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
                        ShowAdvertiserRow { key: "{advertiser.brand}", advertiser }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowAdvertiserRow(advertiser: Advertiser) -> Element {
    let days = advertiser
        .longest_days
        .map_or_else(|| "-".to_string(), |count| format!("{count} days"));
    rsx! {
        tr { class: "border-b border-border transition-colors last:border-0 hover:bg-muted/40",
            td { class: "p-3 font-medium text-foreground", "{advertiser.brand}" }
            td { class: "p-3 text-right tabular-nums", "{advertiser.ad_count}" }
            td { class: "p-3 text-right tabular-nums text-muted-foreground", "{advertiser.video_count}" }
            td { class: "p-3 text-right tabular-nums", "{days}" }
            td { class: "hidden p-3 md:table-cell",
                ShowDomainCell { domain: advertiser.landing_domain.clone(), shop_id: advertiser.shop_id.clone() }
            }
            td { class: "hidden p-3 text-right text-xs text-muted-foreground lg:table-cell", "{format_time(&advertiser.last_seen_at)}" }
        }
    }
}

#[component]
fn ShowDomainCell(domain: Option<String>, shop_id: Option<String>) -> Element {
    let Some(name) = domain else {
        return rsx! { span { class: "text-muted-foreground", "-" } };
    };
    rsx! {
        div { class: "flex items-center gap-2",
            a { class: "cursor-pointer text-muted-foreground hover:text-primary", href: "https://{name}", target: "_blank", rel: "noopener noreferrer", "{name}" }
            if let Some(id) = shop_id {
                Link { to: Route::ShopDetail { id }, class: "inline-flex items-center gap-1 text-xs text-primary hover:underline",
                    ShowIcon { name: IconName::Store, class: "size-3" }
                    "Shop"
                }
            }
        }
    }
}
