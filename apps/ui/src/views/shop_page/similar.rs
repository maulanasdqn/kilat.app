use dioxus::prelude::*;

use super::carousel::use_track_ends;
use super::carousel::ShowPanelTitle;
use super::carousel::ShowRankBadge;
use super::carousel::ShowTrack;
use super::carousel::ShowTrackArrows;
use super::carousel::PANEL;
use crate::api::client::fetch_json;
use crate::api::media::build_small_source;
use crate::api::session::use_api;
use crate::api::shop_types::ProductCard;
use crate::api::shop_types::ShopSummary;
use crate::api::types::Page;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::format::format_count;
use crate::views::paged_list::encode_query_value;
use crate::views::shop_words::format_shop_age;

const ASKED_SHOPS: i64 = 9;
const SHOWN_SHOPS: usize = 8;
const SHOWN_PICTURES: usize = 4;
const TRACK_ID: &str = "shop-similar";
const CHIP: &str = "inline-flex h-7 items-center gap-1 rounded-md border border-border px-2 text-[0.9375rem] text-muted-foreground";

#[component]
pub fn ShowSimilarShops(id: String, niche: String) -> Element {
    let path = format!(
        "/shops?niche={}&sort=launches&per_page={ASKED_SHOPS}",
        encode_query_value(&niche)
    );
    let page = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<Page<ShopSummary>>(&path).await }
    });
    let shops: Vec<ShopSummary> = page
        .read()
        .clone()
        .and_then(Result::ok)
        .map(|page| page.data)
        .unwrap_or_default();
    let shops: Vec<ShopSummary> = shops
        .into_iter()
        .filter(|shop| shop.id != id)
        .take(SHOWN_SHOPS)
        .collect();
    let ends = use_track_ends();
    if shops.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: PANEL,
            div { class: "flex flex-wrap items-center gap-3",
                ShowPanelTitle { icon: IconName::Store, title: "Similar shops" }
                span { class: "text-[0.9375rem] text-muted-foreground", "{niche}" }
                ShowTrackArrows { id: TRACK_ID, ends }
            }
            ShowTrack { id: TRACK_ID, ends,
                for (place, shop) in shops.into_iter().enumerate() {
                    ShowSimilarShop { key: "{shop.id}", place: place + 1, shop }
                }
            }
        }
    }
}

#[component]
fn ShowSimilarShop(place: usize, shop: ShopSummary) -> Element {
    let pictures: Vec<ProductCard> = shop
        .top_products
        .iter()
        .take(SHOWN_PICTURES)
        .cloned()
        .collect();
    rsx! {
        div { class: "relative w-64 shrink-0 snap-start",
            ShowRankBadge { place }
            Link { to: Route::ShopDetail { id: shop.id.clone() }, class: "group flex h-full flex-col gap-2.5 rounded-xl border border-border bg-background/40 p-2.5 outline-none focus-visible:ring-2 focus-visible:ring-ring",
                div { class: "flex flex-wrap gap-1.5",
                    if let Some(age) = shop.age_days.map(format_shop_age) {
                        span { class: CHIP, ShowIcon { name: IconName::Calendar, class: "size-3" } "{age}" }
                    }
                    span { class: CHIP, ShowIcon { name: IconName::SquarePlus, class: "size-3" } "{format_count(shop.launch_count)} new" }
                    if let Some(ads) = shop.ad_count {
                        span { class: CHIP, ShowIcon { name: IconName::Megaphone, class: "size-3" } "{format_count(ads)}" }
                    }
                }
                div { class: "grid grid-cols-4 gap-1.5 rounded-lg bg-muted/50 p-1.5",
                    for picture in pictures {
                        ShowSmallPicture { key: "{picture.id}", picture }
                    }
                }
                div { class: "flex min-w-0 items-center gap-2",
                    span { class: "grid size-7 shrink-0 place-items-center rounded-md bg-primary text-xs font-bold text-primary-foreground", "{shop.name.chars().next().unwrap_or('?').to_uppercase()}" }
                    div { class: "min-w-0",
                        p { class: "truncate text-[0.9375rem] font-medium text-foreground group-hover:underline", "{shop.name}" }
                        p { class: "truncate text-[0.9375rem] text-muted-foreground", "{shop.product_count.map(format_count).unwrap_or_default()} products" }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowSmallPicture(picture: ProductCard) -> Element {
    rsx! {
        div { class: "aspect-square overflow-hidden rounded-md bg-muted",
            if let Some(source) = picture.image_source().map(build_small_source) {
                img { class: "size-full object-cover", src: "{source}", alt: "", loading: "lazy", referrerpolicy: "no-referrer" }
            }
        }
    }
}
