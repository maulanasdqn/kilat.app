use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_words::find_ad_brand;
use crate::views::ad_words::find_ad_state;
use crate::views::ad_words::find_ad_versions;
use crate::views::ad_words::find_small_image;
use crate::views::ad_words::format_ad_run;
use crate::views::ad_words::format_ad_title;
use crate::views::bookmark_drafts::build_ad_bookmark;
use crate::views::market::use_market;
use crate::views::save_menu::SaveLook;
use crate::views::save_menu::ShowSaveButton;
use crate::views::text_language::find_ad_language;

const COVER: &str = "after:absolute after:inset-0 after:rounded-lg outline-none";

#[component]
pub fn ShowAdGrid(ads: Vec<Ad>) -> Element {
    rsx! {
        div { class: "motion-stagger grid grid-cols-1 gap-x-5 gap-y-9 sm:grid-cols-2 xl:grid-cols-3",
            for ad in ads {
                ShowAdCard { key: "{ad.id}", ad }
            }
        }
    }
}

#[component]
pub fn ShowAdCard(ad: Ad, #[props(default)] reason: Option<String>) -> Element {
    let to = Route::AdPage { id: ad.id.clone() };
    let state = find_ad_state(&ad);
    let place = use_market().find_ad_place(&ad);
    rsx! {
        div { class: "flex flex-col gap-3",
            div { class: "group relative flex flex-col gap-3 rounded-lg focus-within:ring-2 focus-within:ring-ring",
                ShowAdPreview { ad: ad.clone() }
                div { class: "flex flex-col gap-1",
                    if let Some(reason) = reason {
                        p { class: "text-[0.9375rem] font-semibold leading-6 text-warning", "{reason}" }
                    }
                    Link { to, class: "line-clamp-2 text-lg font-bold leading-7 text-foreground group-hover:underline {COVER}", lang: find_ad_language(&ad), "{format_ad_title(&ad)}" }
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{format_ad_run(&ad, &[])}" }
                    if let Some(versions) = find_ad_versions(&ad) {
                        p { class: "text-[0.9375rem] font-medium leading-6 text-warning", "{versions}" }
                    } else if let Some(state) = state {
                        p { class: "text-sm leading-5 text-muted-foreground", "{state}" }
                    }
                    if let Some(place) = place {
                        p { class: "text-sm leading-5 text-muted-foreground", "{place}" }
                    }
                }
            }
            div { class: "mt-auto",
                ShowSaveButton { draft: build_ad_bookmark(&ad), look: SaveLook::Wide }
            }
        }
    }
}

#[component]
pub fn ShowAdPreview(ad: Ad) -> Element {
    let alt = format!("Picture of the ad from {}", find_ad_brand(&ad));
    let mut is_broken = use_signal(|| false);
    let image = find_small_image(&ad).filter(|_| !is_broken());
    rsx! {
        div { class: "relative h-[260px] w-full overflow-hidden rounded-lg bg-muted",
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
