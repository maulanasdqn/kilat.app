use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::rival_types::OpeningGroup;
use crate::api::rival_types::RivalPage;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_words::find_small_image;
use crate::views::ad_words::format_ad_title;
use crate::views::format::format_noun_count;
use crate::views::rival_words::format_long_detail;
use crate::views::rival_words::format_run_days;
use crate::views::rival_words::get_opening_label;
use crate::views::text_language::find_ad_language;

const HEAD: &str = "text-xl font-bold leading-7 text-foreground";
const DETAIL: &str = "text-[0.9375rem] leading-6 text-muted-foreground";

#[component]
pub fn ShowLongAds(page: RivalPage) -> Element {
    rsx! {
        section { class: "flex flex-col gap-4 rounded-2xl border border-border bg-card p-5",
            div {
                h2 { class: HEAD, "What they keep running" }
                p { class: DETAIL, "{format_long_detail(&page)}" }
            }
            div { class: "motion-stagger grid grid-cols-2 gap-3 sm:grid-cols-3",
                for ad in page.ads.long.ads {
                    ShowLongAdCard { key: "{ad.id}", ad }
                }
            }
        }
    }
}

#[component]
pub fn ShowOpenings(rows: Vec<OpeningGroup>) -> Element {
    rsx! {
        section { class: "flex flex-col gap-2 rounded-2xl border border-border bg-card p-5",
            h2 { class: HEAD, "How their ads start" }
            div { class: "divide-y divide-border",
                for row in rows {
                    ShowOpening { key: "{get_opening_label(row.opening)}", row }
                }
            }
        }
    }
}

#[component]
fn ShowOpening(row: OpeningGroup) -> Element {
    let label = get_opening_label(row.opening);
    let count = format_noun_count(row.count, "ad");
    rsx! {
        details { class: "group/opening",
            summary { class: "flex min-h-14 cursor-pointer list-none items-center justify-between gap-4 rounded-lg text-base outline-none focus-visible:ring-2 focus-visible:ring-ring",
                span { class: "font-semibold text-foreground", "{label}" }
                span { class: "flex items-center gap-2 text-muted-foreground",
                    "{count}"
                    ShowIcon { name: IconName::ChevronRight, class: "size-5 shrink-0 group-open/opening:rotate-90" }
                }
            }
            div { class: "flex flex-col gap-4 pb-4 pt-1",
                for ad in row.ads {
                    ShowRivalAd { key: "{ad.id}", ad }
                }
            }
        }
    }
}

#[component]
fn ShowRivalAd(ad: Ad) -> Element {
    let mut is_broken = use_signal(|| false);
    let image = find_small_image(&ad).filter(|_| !is_broken());
    rsx! {
        Link { to: Route::AdPage { id: ad.id.clone() }, class: "group flex items-center gap-4 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring",
            div { class: "grid size-18 shrink-0 place-items-center overflow-hidden rounded-lg bg-muted text-muted-foreground",
                if let Some(image) = image {
                    img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
                } else {
                    ShowIcon { name: IconName::Megaphone, class: "size-6" }
                }
            }
            div { class: "min-w-0",
                p { class: "line-clamp-2 break-words text-base font-semibold leading-6 text-foreground group-hover:underline", lang: find_ad_language(&ad), "{format_ad_title(&ad)}" }
                p { class: DETAIL, "{format_run_days(&ad)}" }
            }
        }
    }
}

#[component]
fn ShowLongAdCard(ad: Ad) -> Element {
    let mut is_broken = use_signal(|| false);
    let image = find_small_image(&ad).filter(|_| !is_broken());
    rsx! {
        Link { to: Route::AdPage { id: ad.id.clone() }, class: "motion-lift group flex flex-col overflow-hidden rounded-xl border border-border bg-background/40 outline-none focus-visible:ring-2 focus-visible:ring-ring",
            div { class: "grid aspect-square w-full place-items-center overflow-hidden bg-muted text-muted-foreground",
                if let Some(image) = image {
                    img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
                } else {
                    ShowIcon { name: IconName::Megaphone, class: "size-6" }
                }
            }
            div { class: "flex min-w-0 flex-col gap-0.5 p-3",
                p { class: "line-clamp-2 break-words text-sm font-semibold leading-5 text-foreground group-hover:underline", lang: find_ad_language(&ad), "{format_ad_title(&ad)}" }
                p { class: "text-sm font-semibold tabular-nums text-primary", "{format_run_days(&ad)}" }
            }
        }
    }
}
