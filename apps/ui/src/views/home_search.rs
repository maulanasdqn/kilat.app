use dioxus::prelude::*;

use crate::api::brand_types::Country;
use crate::api::client::fetch_json;
use crate::api::search_types::SearchResults;
use crate::api::shop_types::ProductCard;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_words::find_ad_image;
use crate::views::ads::build_brand_route;
use crate::views::country_words::format_countries;
use crate::views::format::format_noun_count;
use crate::views::load_state::ShowErrorText;
use crate::views::market::add_view;
use crate::views::market::use_market;
use crate::views::paged_list::encode_query_value;

const SEARCH_ROWS: i64 = 5;

pub fn build_search_path(text: &str) -> String {
    format!(
        "/search?q={}&limit={SEARCH_ROWS}",
        encode_query_value(text.trim())
    )
}

fn format_brand_count(ad_count: i64, countries: &[Country]) -> String {
    let count = format_noun_count(ad_count, "ad");
    if countries.is_empty() {
        return count;
    }
    format!("{count} in {}", format_countries(countries))
}

#[component]
pub fn ShowHomeSearch() -> Element {
    let mut text = use_signal(String::new);
    let mut submitted = use_signal(String::new);
    let market = use_market();
    let results = use_resource(move || {
        let query = submitted();
        let view = market.find_view().unwrap_or_default();
        async move {
            if query.is_empty() {
                return None;
            }
            Some(fetch_json::<SearchResults>(&add_view(&build_search_path(&query), &view)).await)
        }
    });
    let mut start = move || submitted.set(text().trim().to_string());
    rsx! {
        div { class: "flex flex-col gap-3",
            label { class: "flex h-12 items-center gap-3 rounded-lg border border-border bg-card px-4 focus-within:border-primary/50",
                ShowIcon { name: IconName::Search, class: "size-5 text-muted-foreground" }
                input { class: "w-full bg-transparent text-base outline-none placeholder:text-muted-foreground", placeholder: "Search ads, products and shops", value: "{text}",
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
            match &*results.read() {
                Some(Some(Ok(found))) if found.is_empty() => rsx! { p { class: "px-1 text-sm text-muted-foreground", "Nothing matches \"{found.query}\"." } },
                Some(Some(Ok(found))) => rsx! { ShowSearchGroups { found: found.clone() } },
                Some(Some(Err(error))) => rsx! { ShowErrorText { error: error.clone() } },
                Some(None) => rsx! {},
                None => rsx! { p { class: "px-1 text-sm text-muted-foreground", "Searching" } },
            }
        }
    }
}

#[component]
fn ShowSearchGroups(found: SearchResults) -> Element {
    let chosen = use_market().list_chosen();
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
            ShowSearchGroup { title: "Brands", icon: IconName::Briefcase, count: found.advertisers.len(),
                for advertiser in found.advertisers.clone() {
                    Link { key: "{advertiser.brand}", class: ROW, to: build_brand_route(&advertiser.brand),
                        ShowRowImage { url: None }
                        ShowRowText { title: advertiser.brand.clone(), detail: format_brand_count(advertiser.ad_count, &chosen) }
                    }
                }
            }
            ShowSearchGroup { title: "Ads", icon: IconName::Megaphone, count: found.ads.len(),
                for ad in found.ads.clone() {
                    Link { key: "{ad.id}", class: ROW, to: Route::AdPage { id: ad.id.clone() },
                        ShowRowImage { url: find_ad_image(&ad) }
                        ShowRowText { title: ad.brand.clone().unwrap_or_else(|| ad.title.clone()), detail: ad.title.clone() }
                    }
                }
            }
            ShowSearchGroup { title: "Products", icon: IconName::ShoppingBag, count: found.products.len(),
                for product in found.products.clone() {
                    Link { key: "{product.id}", class: ROW, to: Route::ProductPage { id: product.id.clone() },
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
