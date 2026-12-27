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
use crate::views::format::format_count;
use crate::views::format::format_noun_count;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::encode_query_value;
use crate::views::shop_place::ShowPanelHead;
use crate::views::shop_place::PANEL;
use crate::views::text_language::find_ad_language;

const SHOWN_ADS: i64 = 4;

pub fn build_long_ads_path(name: &str) -> String {
    let name = encode_query_value(name);
    format!("/ads?brand={name}&sort=running&per_page={SHOWN_ADS}")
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
    let path = build_long_ads_path(&name);
    let page = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<Page<Ad>>(&path).await }
    });
    let found = page.read().clone();
    let body = match found {
        None => rsx! { ShowLoadingRows {} },
        Some(Err(error)) => rsx! { ShowErrorText { error } },
        Some(Ok(page)) => rsx! { ShowAdRows { name: name.clone(), page } },
    };
    rsx! {
        section { class: PANEL, {body} }
    }
}

#[component]
fn ShowAdRows(name: String, page: Page<Ad>) -> Element {
    let total = page.meta.total_count();
    let all = (total > SHOWN_ADS).then(|| build_brand_route(&name));
    rsx! {
        ShowPanelHead { icon: IconName::Megaphone, title: "Ads", count: format_count(total), all }
        p { class: "text-sm leading-5 text-muted-foreground", "{format_ads_detail(total)}" }
        div { class: "grid gap-3 sm:grid-cols-2",
            for ad in page.data {
                ShowAdRow { key: "{ad.id}", ad }
            }
        }
    }
}

#[component]
fn ShowAdRow(ad: Ad) -> Element {
    let mut is_broken = use_signal(|| false);
    let image = find_small_image(&ad).filter(|_| !is_broken());
    rsx! {
        Link { to: Route::AdPage { id: ad.id.clone() }, class: "motion-lift group flex items-center gap-3 rounded-xl border border-border bg-background/40 p-2.5 outline-none focus-visible:ring-2 focus-visible:ring-ring",
            div { class: "grid size-16 shrink-0 place-items-center overflow-hidden rounded-lg bg-muted text-muted-foreground",
                if let Some(image) = image {
                    img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
                } else {
                    ShowIcon { name: IconName::Megaphone, class: "size-5" }
                }
            }
            div { class: "min-w-0",
                p { class: "line-clamp-2 break-words text-sm font-semibold leading-5 text-foreground group-hover:underline", lang: find_ad_language(&ad), "{format_ad_title(&ad)}" }
                p { class: "text-xs leading-5 text-muted-foreground", "{format_ad_run(&ad, &[])}" }
            }
        }
    }
}

#[cfg(test)]
#[path = "shop_ads_tests.rs"]
mod tests;
