use dioxus::prelude::*;

use crate::api::client::send_json;
use crate::api::client::ApiError;
use crate::api::types::CollectRequest;
use crate::api::types::CollectResponse;
use crate::ui::button::ShowButton;
use crate::ui::card::ShowCard;
use crate::ui::card::ShowCardContent;
use crate::ui::card::ShowCardHeader;
use crate::ui::empty_state::ShowEmptyState;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::page_header::ShowPageHeader;
use crate::ui::segmented::SegmentOption;
use crate::ui::segmented::ShowSegmented;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::ad_list::ShowAdGrid;
use crate::views::country_select::ShowCountrySelect;
use crate::views::load_state::ShowErrorText;
use crate::views::product_table::ShowProductTable;

struct SourceChoice {
    value: &'static str,
    label: &'static str,
    hint: &'static str,
    example: &'static str,
}

const AD_SOURCE_END: &str = "_ads";
const SOURCES: [SourceChoice; 5] = [
    SourceChoice {
        value: "tokopedia",
        label: "Tokopedia",
        hint: "A search keyword. Gets the first 60 products.",
        example: "skincare",
    },
    SourceChoice {
        value: "lazada",
        label: "Lazada",
        hint: "A search keyword. Gets the first 40 products.",
        example: "skincare",
    },
    SourceChoice {
        value: "meta_ads",
        label: "Meta ads",
        hint: "A search keyword. Gets about 30 active ads in one country.",
        example: "skincare",
    },
    SourceChoice {
        value: "google_ads",
        label: "Google ads",
        hint: "An advertiser domain, not a keyword.",
        example: "skintific.com",
    },
    SourceChoice {
        value: "shopify",
        label: "Shopify",
        hint: "A Shopify store domain. Gets up to 250 products and the best-seller order.",
        example: "allbirds.com",
    },
];

fn find_source(value: &str) -> &'static SourceChoice {
    SOURCES
        .iter()
        .find(|choice| choice.value == value)
        .unwrap_or(&SOURCES[0])
}

fn build_source_options() -> Vec<SegmentOption> {
    SOURCES
        .iter()
        .map(|choice| SegmentOption {
            value: choice.value.to_string(),
            label: choice.label.to_string(),
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
struct CollectState {
    source: Signal<String>,
    query: Signal<String>,
    country: Signal<String>,
    is_running: Signal<bool>,
    outcome: Signal<Option<Result<CollectResponse, ApiError>>>,
}

fn start_collection(mut state: CollectState, toasts: Toasts) {
    let query = (state.query)().trim().to_string();
    if query.is_empty() || (state.is_running)() {
        return;
    }
    state.is_running.set(true);
    state.outcome.set(None);
    let body = CollectRequest {
        source: (state.source)(),
        query,
        country: Some((state.country)()).filter(|code| !code.is_empty()),
    };
    spawn(async move {
        let answer = send_json("/collect", &body).await;
        if answer.is_ok() {
            toasts.show(IconName::CircleCheck, "The collection finished.");
        }
        state.outcome.set(Some(answer));
        state.is_running.set(false);
    });
}

#[component]
pub fn ShowCollect() -> Element {
    let state = CollectState {
        source: use_signal(|| SOURCES[0].value.to_string()),
        query: use_signal(|| SOURCES[0].example.to_string()),
        country: use_signal(String::new),
        is_running: use_signal(|| false),
        outcome: use_signal(|| None),
    };
    let is_running = (state.is_running)();
    rsx! {
        ShowPageHeader { title: "Collect", description: "Open a site in the cluster browser and save its products or ads." }
        ShowCollectForm { state }
        match (state.outcome)() {
            None if is_running => rsx! { ShowCard { ShowEmptyState { icon: IconName::Loader, title: "The browser is open", description: "kilat waits for the page and reads the results." } } },
            None => rsx! {},
            Some(Err(error)) => rsx! { ShowErrorText { error } },
            Some(Ok(response)) => rsx! { ShowCollectResult { response } },
        }
    }
}

#[component]
fn ShowCollectForm(state: CollectState) -> Element {
    let toasts = use_toasts();
    let CollectState {
        mut source,
        mut query,
        country,
        is_running,
        ..
    } = state;
    let choice = find_source(&source());
    rsx! {
        ShowCard {
            ShowCardContent { class: "space-y-4 pt-5",
                ShowSegmented {
                    options: build_source_options(),
                    selected: source(),
                    on_select: move |value: String| {
                        query.set(find_source(&value).example.to_string());
                        source.set(value);
                    },
                }
                div { class: "flex flex-col gap-3 sm:flex-row",
                    label { class: "flex h-11 flex-1 items-center gap-2 rounded-md border border-border bg-background/60 px-3 focus-within:border-primary/50",
                        ShowIcon { name: IconName::Search, class: "text-muted-foreground" }
                        input { class: "w-full bg-transparent text-sm outline-none", value: "{query}", placeholder: "{choice.example}", oninput: move |event| query.set(event.value()), onkeydown: move |event| if event.key() == Key::Enter { start_collection(state, toasts) } }
                    }
                    if source().ends_with(AD_SOURCE_END) {
                        ShowCountrySelect { country }
                    }
                    ShowButton { class: "h-11 px-6", disabled: is_running(), onclick: move |_| start_collection(state, toasts),
                        if is_running() { ShowIcon { name: IconName::Loader, class: "animate-spin" } "Collecting" } else { ShowIcon { name: IconName::Play, class: "fill-current" } "Collect" }
                    }
                }
                p { class: "text-xs text-muted-foreground", "{choice.hint} A run takes 10 to 60 seconds." }
            }
        }
    }
}

#[component]
fn ShowCollectResult(response: CollectResponse) -> Element {
    let product_count = response.products.len();
    let ad_count = response.ads.len();
    let is_empty = product_count == 0 && ad_count == 0;
    rsx! {
        ShowCard { class: "overflow-hidden",
            ShowCardHeader {
                h3 { class: "font-semibold", "Saved {product_count} products and {ad_count} ads" }
                span { class: "font-mono text-xs text-muted-foreground", "job {response.job_id}" }
            }
            if is_empty {
                ShowEmptyState { icon: IconName::Inbox, title: "The site returned no rows", description: "Try another keyword or domain." }
            }
            if product_count > 0 {
                ShowProductTable { products: response.products.clone() }
            }
        }
        if ad_count > 0 {
            ShowAdGrid { ads: response.ads.clone() }
        }
    }
}
