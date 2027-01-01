use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_table::ShowAdTable;
use crate::views::ad_words::ad_source::find_other_runner;
use crate::views::ad_words::ad_source::format_ad_source;
use crate::views::ad_words::find_ad_brand;
use crate::views::ad_words::find_ad_versions;
use crate::views::ad_words::find_small_image;
use crate::views::ad_words::format_ad_title;
use crate::views::ad_words::format_card_line;
use crate::views::ad_words::is_seen_live;
use crate::views::bookmark_drafts::build_ad_bookmark;
use crate::views::format::format_noun_count;
use crate::views::market::use_market;
use crate::views::save_menu::SaveLook;
use crate::views::save_menu::ShowSaveButton;
use crate::views::text_language::find_ad_language;

const COVER: &str = "after:absolute after:inset-0 outline-none";

#[component]
pub fn ShowAdRows(ads: Vec<Ad>, is_loading: bool, owner: Option<String>) -> Element {
    rsx! {
        div { class: if is_loading { "transition-opacity opacity-60" } else { "transition-opacity" },
            ShowAdTable { ads: ads.clone() }
            div { class: "xl:hidden", ShowAdGrid { owner, ads } }
        }
    }
}

#[component]
pub fn ShowAdGrid(ads: Vec<Ad>, #[props(default)] owner: Option<String>) -> Element {
    rsx! {
        div { class: "motion-stagger grid grid-cols-1 gap-5 sm:grid-cols-2 xl:grid-cols-3",
            for ad in ads {
                ShowAdCard { key: "{ad.id}", reason: owner.as_deref().and_then(|owner| find_other_runner(&ad, owner)), ad }
            }
        }
    }
}

#[component]
pub fn ShowAdCard(ad: Ad, #[props(default)] reason: Option<String>) -> Element {
    let to = Route::AdPage { id: ad.id.clone() };
    let (line, state) = format_card_line(&ad);
    let place = use_market().find_ad_place(&ad);
    let place = format_ad_source(&ad, place.as_deref());
    rsx! {
        div { class: "motion-lift group relative flex flex-col overflow-hidden rounded-2xl border border-border bg-card focus-within:ring-2 focus-within:ring-ring",
            div { class: "relative",
                ShowAdPreview { ad: ad.clone() }
                ShowDaysBadge { ad: ad.clone() }
                div { class: "absolute bottom-3 right-3 z-10",
                    ShowSaveButton { draft: build_ad_bookmark(&ad), look: SaveLook::Icon }
                }
            }
            div { class: "flex flex-1 flex-col gap-1 p-4",
                if let Some(reason) = reason {
                    p { class: "text-sm font-semibold leading-5 text-warning", "{reason}" }
                }
                Link { to, class: "line-clamp-2 text-[1.0625rem] font-semibold leading-6 text-foreground group-hover:underline {COVER}", lang: find_ad_language(&ad), "{format_ad_title(&ad)}" }
                p { class: "text-sm leading-5 text-muted-foreground", "{line}" }
                if let Some(versions) = find_ad_versions(&ad) {
                    p { class: "text-sm font-medium leading-5 text-warning", "{versions}" }
                } else if let Some(state) = state {
                    p { class: "text-xs leading-5 text-muted-foreground", "{state}" }
                }
                if let Some(place) = place {
                    p { class: "text-xs leading-5 text-muted-foreground", "{place}" }
                }
            }
        }
    }
}

#[component]
fn ShowDaysBadge(ad: Ad) -> Element {
    let Some(days) = ad.days_running.filter(|days| *days > 0) else {
        return rsx! {};
    };
    let dot = if is_seen_live(&ad) {
        "bg-bolt"
    } else {
        "bg-white/50"
    };
    rsx! {
        span { class: "absolute left-3 top-3 inline-flex items-center gap-1.5 rounded-full bg-black/70 px-2.5 py-1 text-xs font-semibold text-white backdrop-blur",
            span { class: "size-1.5 rounded-full {dot}" }
            "{format_noun_count(days, \"day\")}"
        }
    }
}

#[component]
pub fn ShowAdPreview(ad: Ad) -> Element {
    let alt = format!("Picture of the ad from {}", find_ad_brand(&ad));
    let mut is_broken = use_signal(|| false);
    let image = find_small_image(&ad).filter(|_| !is_broken());
    rsx! {
        div { class: "relative h-[240px] w-full overflow-hidden bg-muted",
            if let Some(image) = image {
                img { class: "size-full object-cover", src: "{image}", alt, loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
            } else if let Some(video) = ad.video_url.clone() {
                video { class: "size-full object-cover", src: "{video}", preload: "metadata", muted: true }
            } else {
                ShowMissingPicture {}
            }
            if ad.video_url.is_some() {
                span { class: "absolute right-3 top-3 inline-flex items-center gap-1 rounded-md bg-background/85 px-2 py-1 text-xs font-medium text-foreground",
                    ShowIcon { name: IconName::Play, class: "size-3" }
                    "Video"
                }
            }
        }
    }
}

#[component]
pub fn ShowMissingPicture() -> Element {
    rsx! {
        div { class: "grid size-full place-items-center p-6 text-center text-sm text-muted-foreground", "kilat cannot show the picture of this ad" }
    }
}
