use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_words::find_ad_brand;
use crate::views::ad_words::find_ad_state;
use crate::views::ad_words::find_small_image;
use crate::views::ad_words::format_ad_title;
use crate::views::ad_words::is_seen_live;
use crate::views::ad_words::list_ad_places;
use crate::views::bookmark_drafts::build_ad_bookmark;
use crate::views::format::format_count;
use crate::views::format::format_noun_count;
use crate::views::save_menu::ShowSaveButton;
use crate::views::table_parts::ShowHeadCell;
use crate::views::table_parts::CELL;
use crate::views::table_parts::HEAD;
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
                        ShowHeadCell { icon: IconName::Megaphone, label: "Ad", width: "" }
                        ShowHeadCell { icon: IconName::Activity, label: "Running", width: "w-36" }
                        ShowHeadCell { icon: IconName::Copy, label: "Versions", width: "w-36" }
                        ShowHeadCell { icon: IconName::Globe, label: "Where", width: "w-44" }
                        ShowHeadCell { icon: IconName::Eye, label: "Last seen", width: "w-48" }
                        th { class: "{HEAD} w-28", span { class: "sr-only", "Save" } }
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
    let state = find_ad_state(&ad).unwrap_or_else(|| "–".to_string());
    rsx! {
        tr { class: TABLE_ROW,
            td { class: CELL,
                div { class: "flex gap-3",
                    ShowAdThumb { ad: ad.clone() }
                    div { class: "min-w-0",
                        Link { to, class: ROW_LINK, lang: find_ad_language(&ad), "{format_ad_title(&ad)}" }
                        p { class: "{SMALL} truncate", "{find_ad_brand(&ad)}" }
                    }
                }
            }
            td { class: CELL, ShowRunCell { ad: ad.clone() } }
            td { class: CELL, ShowVersionCell { count: ad.version_count, live: ad.live_count } }
            td { class: CELL, ShowWhereCell { ad: ad.clone() } }
            td { class: CELL, p { class: SMALL, "{state}" } }
            td { class: "{CELL} text-right",
                div { class: "relative z-10 inline-flex", ShowSaveButton { draft: build_ad_bookmark(&ad) } }
            }
        }
    }
}

#[component]
fn ShowAdThumb(ad: Ad) -> Element {
    let mut is_broken = use_signal(|| false);
    let image = find_small_image(&ad).filter(|_| !is_broken());
    rsx! {
        div { class: "relative size-16 shrink-0 overflow-hidden rounded-lg bg-muted",
            if let Some(image) = image {
                img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
            } else if let Some(video) = ad.video_url.clone() {
                video { class: "size-full object-cover", src: "{video}", preload: "metadata", muted: true }
            } else {
                div { class: "grid size-full place-items-center text-muted-foreground", ShowIcon { name: IconName::Image, class: "size-5" } }
            }
            if ad.video_url.is_some() {
                span { class: "absolute bottom-1 right-1 grid size-5 place-items-center rounded-full bg-background/85 text-foreground", ShowIcon { name: IconName::Play, class: "size-3" } }
            }
        }
    }
}

#[component]
fn ShowRunCell(ad: Ad) -> Element {
    let Some(days) = ad.days_running else {
        return rsx! { p { class: SMALL, "–" } };
    };
    let state = if is_seen_live(&ad) {
        "still running"
    } else {
        "in total"
    };
    rsx! {
        p { class: STRONG, {format_noun_count(days, "day")} }
        p { class: SMALL, "{state}" }
    }
}

#[component]
fn ShowVersionCell(count: i64, live: i64) -> Element {
    rsx! {
        p { class: STRONG, {format_count(count)} }
        if live > 0 {
            p { class: "text-sm leading-5 text-success", "{live} run today" }
        } else {
            p { class: SMALL, if count == 1 { "version" } else { "versions" } }
        }
    }
}

#[component]
fn ShowWhereCell(ad: Ad) -> Element {
    let places = list_ad_places(&ad);
    let countries = ad.countries.len();
    if places.is_empty() && countries == 0 {
        return rsx! { p { class: SMALL, "–" } };
    }
    rsx! {
        if !places.is_empty() {
            p { class: "line-clamp-2 text-sm leading-5 text-foreground", {places.join(", ")} }
        }
        if countries > 0 {
            p { class: SMALL, if countries == 1 { "1 country" } else { "{countries} countries" } }
        }
    }
}
