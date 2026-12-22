use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiTarget;
use crate::api::session::use_api;
use crate::api::types::Ad;
use crate::ui::button::Button;
use crate::ui::button::ButtonVariant;
use crate::ui::card::Card;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::segmented::SegmentOption;
use crate::ui::segmented::Segmented;
use crate::views::ad_list::AdGrid;
use crate::views::load_state::ErrorCard;
use crate::views::load_state::LoadingCard;

const AD_LIMIT_PATH: &str = "/ads?limit=200";
const ALL_SOURCES: &str = "all";
const SOURCE_FILTERS: [(&str, &str); 3] = [
    (ALL_SOURCES, "All"),
    ("meta_ads", "Meta"),
    ("google_ads", "Google"),
];

fn filter_ads(ads: &[Ad], source: &str, query: &str) -> Vec<Ad> {
    let query = query.to_lowercase();
    ads.iter()
        .filter(|ad| source == ALL_SOURCES || ad.source == source)
        .filter(|ad| {
            let brand = ad.brand.clone().unwrap_or_default().to_lowercase();
            let body = ad.body.clone().unwrap_or_default().to_lowercase();
            query.is_empty()
                || brand.contains(&query)
                || body.contains(&query)
                || ad.title.to_lowercase().contains(&query)
        })
        .cloned()
        .collect()
}

fn build_source_options() -> Vec<SegmentOption> {
    SOURCE_FILTERS
        .iter()
        .map(|(value, label)| SegmentOption {
            value: value.to_string(),
            label: label.to_string(),
        })
        .collect()
}

#[component]
pub fn Ads() -> Element {
    let mut ads = use_api(|connection| {
        fetch_json::<Vec<Ad>>(ApiTarget::build_tenant_target(connection, AD_LIMIT_PATH))
    });
    rsx! {
        PageHeader { title: "Ads", description: "Active ads from the Meta Ad Library and Google Ads Transparency.",
            Button { variant: ButtonVariant::Outline, onclick: move |_| ads.restart(),
                Icon { name: IconName::Refresh }
                "Refresh"
            }
        }
        match &*ads.read() {
            None => rsx! { LoadingCard {} },
            Some(Err(error)) => rsx! { ErrorCard { error: error.clone() } },
            Some(Ok(list)) => rsx! { AdBrowser { ads: list.clone() } },
        }
    }
}

#[component]
fn AdBrowser(ads: Vec<Ad>) -> Element {
    let mut source = use_signal(|| ALL_SOURCES.to_string());
    let mut query = use_signal(String::new);
    let shown = filter_ads(&ads, &source(), &query());
    let count = shown.len();
    rsx! {
        Card { class: "flex flex-col gap-3 p-4 lg:flex-row lg:items-center lg:justify-between",
            Segmented { options: build_source_options(), selected: source(), on_select: move |value| source.set(value) }
            div { class: "flex items-center gap-3",
                span { class: "text-xs text-muted-foreground", "{count} ads" }
                label { class: "flex h-9 items-center gap-2 rounded-md border border-border bg-background/60 px-3 text-sm focus-within:border-primary/50 lg:w-72",
                    Icon { name: IconName::Search, class: "text-muted-foreground" }
                    input { class: "w-full bg-transparent outline-none placeholder:text-muted-foreground", placeholder: "Search by brand or text", value: "{query}", oninput: move |event| query.set(event.value()) }
                }
            }
        }
        if shown.is_empty() {
            Card { EmptyState { icon: IconName::Megaphone, title: "No ads", description: "Collect ads on the Collect page." } }
        } else {
            AdGrid { ads: shown }
        }
    }
}
