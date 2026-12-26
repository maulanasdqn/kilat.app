use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::client::fetch_json;
use crate::api::page_counts::PageCounts;
use crate::api::session::use_api;
use crate::api::types::Page;
use crate::route::Route;
use crate::views::ad_list::ShowMissingPicture;
use crate::views::ad_words::find_small_image;
use crate::views::ad_words::format_first_found;
use crate::views::ads::build_brand_route;
use crate::views::format::format_noun_count;
use crate::views::paged_list::encode_query_value;

const MORE_ADS: usize = 3;
const TITLE: &str = "text-lg font-bold leading-7 text-foreground";

#[component]
pub fn ShowMoreAds(brand: String, id: String) -> Element {
    let name = encode_query_value(&brand);
    let path = format!("/ads?sort=running&per_page=4&brand={name}");
    let ads = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<Page<Ad>>(&path).await }
    });
    let Some(Ok(page)) = ads.read().clone() else {
        return rsx! {};
    };
    let others: Vec<Ad> = page.data.into_iter().filter(|ad| ad.id != id).collect();
    if others.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "flex flex-col gap-3 lg:col-span-2",
            div { class: "flex items-center justify-between gap-3",
                h2 { class: TITLE, "More from {brand}" }
                Link { to: build_brand_route(&brand), class: "inline-flex h-11 shrink-0 items-center text-base font-semibold text-foreground hover:underline", "All {page.meta.total_count()}" }
            }
            div { class: "grid grid-cols-2 gap-3 lg:grid-cols-3 lg:gap-5 max-lg:[&>*:nth-child(3)]:hidden",
                for ad in others.into_iter().take(MORE_ADS) {
                    ShowSmallAd { key: "{ad.id}", ad }
                }
            }
        }
    }
}

#[component]
fn ShowSmallAd(ad: Ad) -> Element {
    let run = ad.days_running.map_or_else(
        || format_first_found(ad.days_since_found),
        |days| format!("Ran for {}", format_noun_count(days, "day")),
    );
    rsx! {
        Link { to: Route::AdPage { id: ad.id.clone() }, class: "flex flex-col gap-2 text-sm font-medium text-foreground hover:underline",
            div { class: "h-[150px] overflow-hidden lg:h-44 rounded-lg bg-muted",
                if let Some(image) = find_small_image(&ad) {
                    img { class: "size-full object-cover", src: "{image}", alt: "{ad.title}", loading: "lazy", referrerpolicy: "no-referrer" }
                } else {
                    ShowMissingPicture {}
                }
            }
            "{run}"
        }
    }
}
