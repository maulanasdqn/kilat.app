use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::{ApiError, ApiTarget};
use crate::api::search_types::SearchResults;
use crate::api::session::use_session;
use crate::api::shop_types::ProductCard;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_list::find_ad_image;
use crate::views::format::format_noun_count;
use crate::views::load_state::ShowErrorText;
use crate::views::paged_list::encode_query_value;

const SEARCH_ROWS: i64 = 5;

#[derive(Clone, PartialEq)]
enum SearchState {
    Idle,
    Found(SearchResults),
    Failed(ApiError),
}

pub fn build_search_path(text: &str) -> String {
    format!(
        "/search?q={}&limit={SEARCH_ROWS}",
        encode_query_value(text.trim())
    )
}

#[component]
pub fn ShowHomeSearch() -> Element {
    let session = use_session();
    let mut text = use_signal(String::new);
    let mut submitted = use_signal(String::new);
    let results = use_resource(move || {
        let query = submitted();
        let connection = (session.connection)();
        async move {
            let Some(connection) = connection.filter(|_| !query.is_empty()) else {
                return SearchState::Idle;
            };
            let path = build_search_path(&query);
            let target = ApiTarget::build_tenant_target(connection, &path);
            match fetch_json::<SearchResults>(target).await {
                Ok(found) => SearchState::Found(found),
                Err(error) => SearchState::Failed(error),
            }
        }
    });
    let mut start = move || submitted.set(text().trim().to_string());
    rsx! {
        div { class: "flex flex-col gap-3",
            label { class: "flex h-12 items-center gap-3 rounded-lg border border-border bg-card px-4 focus-within:border-primary/50",
                ShowIcon { name: IconName::Search, class: "size-5 text-muted-foreground" }
                input { class: "w-full bg-transparent text-base outline-none placeholder:text-muted-foreground", placeholder: "Search shops, ads, advertisers and products, then press Enter", value: "{text}",
                    oninput: move |event| text.set(event.value()),
                    onkeydown: move |event| if event.key() == Key::Enter { start() },
                }
                if !submitted().is_empty() {
                    button { class: "cursor-pointer text-muted-foreground hover:text-foreground", title: "Clear the search",
                        onclick: move |_| { text.set(String::new()); submitted.set(String::new()); },
                        ShowIcon { name: IconName::X, class: "size-4" }
                    }
                }
            }
            ShowSearchOutcome { outcome: results.read().clone() }
        }
    }
}

#[component]
fn ShowSearchOutcome(outcome: Option<SearchState>) -> Element {
    match outcome {
        Some(SearchState::Found(found)) if found.is_empty() => {
            rsx! { p { class: "px-1 text-sm text-muted-foreground", "Nothing matches \"{found.query}\"." } }
        }
        Some(SearchState::Found(found)) => rsx! { ShowSearchGroups { found } },
        Some(SearchState::Failed(error)) => rsx! { ShowErrorText { error } },
        Some(SearchState::Idle) => rsx! {},
        None => rsx! { p { class: "px-1 text-sm text-muted-foreground", "Searching" } },
    }
}

#[component]
fn ShowSearchGroups(found: SearchResults) -> Element {
    rsx! {
        div { class: "animate-in fade-in grid grid-cols-1 gap-3 md:grid-cols-2 xl:grid-cols-4",
            ShowSearchGroup { title: "Shops", icon: IconName::Store, count: found.shops.len(),
                for shop in found.shops.clone() {
                    Link { key: "{shop.id}", class: ROW, to: Route::ShopDetail { id: shop.id.clone() },
                        ShowRowImage { url: shop.top_products.iter().find_map(ProductCard::image_source) }
                        ShowRowText { title: shop.name.clone(), detail: shop.domain.clone() }
                    }
                }
            }
            ShowSearchGroup { title: "Advertisers", icon: IconName::Briefcase, count: found.advertisers.len(),
                for advertiser in found.advertisers.clone() {
                    Link { key: "{advertiser.brand}", class: ROW, to: Route::Advertisers {},
                        ShowRowImage { url: None }
                        ShowRowText { title: advertiser.brand.clone(), detail: format_noun_count(advertiser.ad_count, "ad") }
                    }
                }
            }
            ShowSearchGroup { title: "Ads", icon: IconName::Megaphone, count: found.ads.len(),
                for ad in found.ads.clone() {
                    a { key: "{ad.id}", class: ROW, href: "{ad.source_url}", target: "_blank", rel: "noopener noreferrer",
                        ShowRowImage { url: find_ad_image(&ad) }
                        ShowRowText { title: ad.brand.clone().unwrap_or_else(|| ad.title.clone()), detail: ad.title.clone() }
                    }
                }
            }
            ShowSearchGroup { title: "Products", icon: IconName::ShoppingBag, count: found.products.len(),
                for product in found.products.clone() {
                    a { key: "{product.id}", class: ROW, href: "{product.source_url}", target: "_blank", rel: "noopener noreferrer",
                        ShowRowImage { url: product.image_source() }
                        ShowRowText { title: product.title.clone(), detail: product.shop_name.clone().unwrap_or_default() }
                    }
                }
            }
        }
    }
}

const ROW: &str = "flex cursor-pointer items-center gap-3 rounded-md px-2 py-1.5 transition-colors hover:bg-muted";

#[component]
fn ShowSearchGroup(
    title: &'static str,
    icon: IconName,
    count: usize,
    children: Element,
) -> Element {
    rsx! {
        div { class: "rounded-lg border border-border bg-card p-2",
            div { class: "flex items-center gap-2 px-2 pb-1 text-xs font-medium text-muted-foreground",
                ShowIcon { name: icon, class: "size-3.5" }
                "{title}"
                span { class: "ml-auto", "{count}" }
            }
            if count == 0 {
                p { class: "px-2 py-1.5 text-xs text-muted-foreground", "No match" }
            }
            {children}
        }
    }
}

#[component]
fn ShowRowImage(url: Option<String>) -> Element {
    rsx! {
        div { class: "grid size-8 shrink-0 place-items-center overflow-hidden rounded bg-muted text-muted-foreground",
            if let Some(url) = url {
                img { class: "size-full object-cover", src: "{url}", alt: "", loading: "lazy", referrerpolicy: "no-referrer" }
            }
        }
    }
}

#[component]
fn ShowRowText(title: String, detail: String) -> Element {
    rsx! {
        div { class: "min-w-0",
            p { class: "truncate text-sm text-foreground", title: "{title}", "{title}" }
            p { class: "truncate text-xs text-muted-foreground", "{detail}" }
        }
    }
}

#[cfg(test)]
#[path = "home_search_tests.rs"]
mod tests;
