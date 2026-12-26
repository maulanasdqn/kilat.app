use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::client::fetch_json;
use crate::api::page_counts::PageCounts;
use crate::api::session::use_api;
use crate::api::types::Page;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_words::find_small_image;
use crate::views::ad_words::format_ad_run;
use crate::views::ad_words::format_ad_title;
use crate::views::ads::build_brand_route;
use crate::views::format::format_noun_count;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::encode_query_value;
use crate::views::shop_place::WIDE_LINK;
use crate::views::text_language::find_ad_language;

pub fn build_first_ad_path(name: &str) -> String {
    let name = encode_query_value(name);
    format!("/ads?brand={name}&sort=running&per_page=1")
}

pub fn format_ads_detail(total: i64) -> String {
    match total {
        0 => "kilat found no ad of this shop yet".to_string(),
        1 => "1 ad in all countries".to_string(),
        _ => format!(
            "{} in all countries. The longest first",
            format_noun_count(total, "ad")
        ),
    }
}

#[component]
pub fn ShowShopAds(name: String) -> Element {
    let path = build_first_ad_path(&name);
    let page = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<Page<Ad>>(&path).await }
    });
    let found = page.read().clone();
    let page = match found {
        None => return rsx! { ShowLoadingRows {} },
        Some(Err(error)) => return rsx! { ShowErrorText { error } },
        Some(Ok(page)) => page,
    };
    let total = page.meta.total_count();
    rsx! {
        section { class: "flex flex-col gap-4",
            div {
                h2 { class: "text-xl font-bold leading-7 text-foreground", "Its ads" }
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{format_ads_detail(total)}" }
            }
            for ad in page.data {
                ShowAdRow { key: "{ad.id}", ad }
            }
            if total > 1 {
                Link { to: build_brand_route(&name), class: WIDE_LINK, "See all {format_noun_count(total, \"ad\")}" }
            }
        }
    }
}

#[component]
fn ShowAdRow(ad: Ad) -> Element {
    let mut is_broken = use_signal(|| false);
    let image = find_small_image(&ad).filter(|_| !is_broken());
    rsx! {
        Link { to: Route::AdPage { id: ad.id.clone() }, class: "group flex items-center gap-4 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring",
            div { class: "grid size-20 shrink-0 place-items-center overflow-hidden rounded-lg bg-muted text-muted-foreground",
                if let Some(image) = image {
                    img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
                } else {
                    ShowIcon { name: IconName::Megaphone, class: "size-6" }
                }
            }
            div { class: "min-w-0",
                p { class: "line-clamp-2 break-words text-base font-semibold leading-6 text-foreground group-hover:underline", lang: find_ad_language(&ad), "{format_ad_title(&ad)}" }
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{format_ad_run(&ad, &[])}" }
            }
        }
    }
}

#[cfg(test)]
#[path = "shop_ads_tests.rs"]
mod tests;
