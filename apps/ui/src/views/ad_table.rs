use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_words::find_ad_brand;
use crate::views::ad_words::find_ad_versions;
use crate::views::ad_words::find_small_image;
use crate::views::ad_words::format_ad_place;
use crate::views::ad_words::format_ad_title;
use crate::views::ad_words::format_seen_day;
use crate::views::ad_words::list_ad_places;
use crate::views::bookmark_drafts::build_ad_bookmark;
use crate::views::format::format_noun_count;
use crate::views::format::format_source;
use crate::views::market::use_market;
use crate::views::save_menu::SaveLook;
use crate::views::save_menu::ShowSaveButton;
use crate::views::table_parts::ShowHeadCell;
use crate::views::table_parts::CELL;
use crate::views::table_parts::ROW_LINK;
use crate::views::table_parts::SMALL;
use crate::views::table_parts::STRONG;
use crate::views::table_parts::TABLE;
use crate::views::table_parts::TABLE_BODY;
use crate::views::table_parts::TABLE_FRAME;
use crate::views::table_parts::TABLE_HEAD;
use crate::views::table_parts::TABLE_ROW;
use crate::views::text_language::find_ad_language;

#[component]
pub fn ShowAdTable(ads: Vec<Ad>) -> Element {
    rsx! {
        div { class: TABLE_FRAME,
            table { class: TABLE,
                thead { class: TABLE_HEAD,
                    tr {
                        ShowHeadCell { label: "Ad", width: "" }
                        ShowHeadCell { label: "Running", width: "w-46" }
                        ShowHeadCell { label: "Where", width: "w-48" }
                        th { class: "w-24", span { class: "sr-only", "Save" } }
                    }
                }
                tbody { class: TABLE_BODY,
                    for ad in ads {
                        ShowAdRow { key: "{ad.id}", ad }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowAdRow(ad: Ad) -> Element {
    let to = Route::AdPage { id: ad.id.clone() };
    let versions = find_ad_versions(&ad);
    let look = if ad.live_count > 0 {
        "text-warning"
    } else {
        "text-muted-foreground"
    };
    rsx! {
        tr { class: TABLE_ROW,
            td { class: CELL,
                div { class: "flex items-center gap-4",
                    ShowAdThumb { ad: ad.clone() }
                    div { class: "flex min-w-0 flex-col gap-1",
                        Link { to, class: ROW_LINK, lang: find_ad_language(&ad), "{format_ad_title(&ad)}" }
                        p { class: "{SMALL} truncate", "{find_ad_brand(&ad)}" }
                        if let Some(versions) = versions {
                            p { class: "text-[0.9375rem] font-medium leading-[1.375rem] {look}", "{versions}" }
                        }
                    }
                }
            }
            td { class: CELL, ShowRunCell { ad: ad.clone() } }
            td { class: CELL, ShowWhereCell { ad: ad.clone() } }
            td { class: CELL,
                div { class: "relative z-10", ShowSaveButton { draft: build_ad_bookmark(&ad), look: SaveLook::Wide } }
            }
        }
    }
}

#[component]
fn ShowAdThumb(ad: Ad) -> Element {
    let mut is_broken = use_signal(|| false);
    let image = find_small_image(&ad).filter(|_| !is_broken());
    rsx! {
        div { class: "relative size-28 shrink-0 overflow-hidden rounded-lg bg-muted",
            if let Some(image) = image {
                img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
            } else if let Some(video) = ad.video_url.clone() {
                video { class: "size-full object-cover", src: "{video}", preload: "metadata", muted: true }
            } else {
                div { class: "grid size-full place-items-center text-muted-foreground", ShowIcon { name: IconName::Image, class: "size-8" } }
            }
            if ad.video_url.is_some() {
                span { class: "absolute bottom-2 left-2 grid size-8 place-items-center rounded-full bg-background/85 text-foreground", ShowIcon { name: IconName::Play, class: "size-4" } }
            }
        }
    }
}

#[component]
fn ShowRunCell(ad: Ad) -> Element {
    let days = ad.days_running.map(|days| format_noun_count(days, "day"));
    let seen = format_seen_day(&ad);
    rsx! {
        if let Some(days) = days.clone() {
            p { class: STRONG, "{days}" }
        }
        if let Some(seen) = seen.clone() {
            p { class: SMALL, "{seen}" }
        }
        if days.is_none() && seen.is_none() {
            p { class: SMALL, "–" }
        }
    }
}

#[component]
fn ShowWhereCell(ad: Ad) -> Element {
    let known = (use_market().known)();
    let places = list_ad_places(&ad);
    let name = if places.is_empty() {
        format_source(&ad.source).to_string()
    } else {
        places.join(", ")
    };
    rsx! {
        p { class: "line-clamp-2 text-[0.9375rem] leading-[1.375rem] text-foreground", "{name}" }
        if let Some(country) = format_ad_place(&ad, &known) {
            p { class: SMALL, "{country}" }
        }
    }
}
