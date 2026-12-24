use dioxus::prelude::*;

use crate::views::bookmark_drafts::build_ad_bookmark;
use crate::views::save_menu::ShowSaveButton;

use crate::api::ad_types::Ad;
use crate::route::Route;
use crate::ui::badge::BadgeVariant;
use crate::ui::badge::ShowBadge;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::format::format_source;
use crate::views::format::format_time;

const IMAGE_PREFIX: &str = "https://tpc.googlesyndication.com/";
const PROVEN_DAYS: i64 = 30;
const LINK: &str = "inline-flex cursor-pointer items-center gap-1 rounded-md border border-border px-2 py-1 text-xs text-muted-foreground hover:bg-muted hover:text-foreground";

pub fn find_ad_image(ad: &Ad) -> Option<String> {
    let legacy = ad
        .body
        .clone()
        .filter(|body| body.starts_with(IMAGE_PREFIX));
    ad.image_source().or(legacy)
}

pub fn find_ad_text(ad: &Ad) -> String {
    let text = ad.body.clone().unwrap_or_default();
    if text.starts_with(IMAGE_PREFIX) {
        return String::new();
    }
    text
}

#[component]
pub fn ShowAdGrid(ads: Vec<Ad>) -> Element {
    rsx! {
        div { class: "motion-stagger grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-3 2xl:grid-cols-4",
            for ad in ads {
                ShowAdCard { key: "{ad.id}", ad }
            }
        }
    }
}

#[component]
fn ShowAdCard(ad: Ad) -> Element {
    let brand = ad
        .brand
        .clone()
        .unwrap_or_else(|| "Unknown brand".to_string());
    let body = find_ad_text(&ad);
    rsx! {
        div { class: "motion-lift flex flex-col overflow-hidden rounded-lg border border-border bg-card",
            ShowAdPreview { ad: ad.clone() }
            div { class: "flex flex-1 flex-col gap-3 p-4",
                div { class: "flex items-center justify-between gap-2",
                    p { class: "truncate text-sm font-semibold text-foreground", title: "{brand}", "{brand}" }
                    div { class: "flex shrink-0 items-center gap-1.5",
                        ShowBadge { variant: BadgeVariant::Secondary, "{format_source(&ad.source)}" }
                        ShowSaveButton { draft: build_ad_bookmark(&ad) }
                    }
                }
                p { class: "line-clamp-2 text-sm font-medium text-foreground", "{ad.title}" }
                if !body.is_empty() {
                    p { class: "line-clamp-3 whitespace-pre-line text-xs leading-relaxed text-muted-foreground", "{body}" }
                }
                ShowAdFacts { ad: ad.clone() }
                ShowAdLinks { ad: ad.clone() }
            }
        }
    }
}

#[component]
fn ShowAdPreview(ad: Ad) -> Element {
    let frame = "relative aspect-video w-full overflow-hidden border-b border-border bg-muted";
    let days = ad.days_running.map(|count| (count, count >= PROVEN_DAYS));
    let mut is_broken = use_signal(|| false);
    let image = find_ad_image(&ad).filter(|_| !is_broken());
    rsx! {
        div { class: frame,
            if let Some(image) = image {
                img { class: "size-full object-contain", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
            } else if let Some(video) = ad.video_url.clone() {
                video { class: "size-full object-contain", src: "{video}", preload: "metadata", muted: true, controls: true }
            } else {
                div { class: "grid size-full place-items-center text-muted-foreground", ShowIcon { name: IconName::Megaphone, class: "size-6" } }
            }
            if let Some((count, is_proven)) = days {
                span { class: if is_proven { "absolute left-2 top-2 rounded bg-primary px-1.5 py-0.5 text-[11px] font-semibold text-primary-foreground" } else { "absolute left-2 top-2 rounded bg-background/85 px-1.5 py-0.5 text-[11px] font-medium text-foreground" },
                    "{count} days"
                }
            }
            if ad.video_url.is_some() {
                span { class: "absolute right-2 top-2 inline-flex items-center gap-1 rounded bg-background/85 px-1.5 py-0.5 text-[11px] text-foreground",
                    ShowIcon { name: IconName::Play, class: "size-3" }
                    "Video"
                }
            }
        }
    }
}

#[component]
fn ShowAdFacts(ad: Ad) -> Element {
    let platforms = ad.platforms.join(" · ");
    let started = ad
        .started_at
        .as_deref()
        .map(format_time)
        .unwrap_or_default();
    rsx! {
        div { class: "mt-auto flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-muted-foreground",
            if let Some(action) = ad.call_to_action.clone() {
                ShowBadge { variant: BadgeVariant::Default, "{action}" }
            }
            if !platforms.is_empty() {
                span { class: "capitalize", "{platforms}" }
            }
            if !started.is_empty() {
                span { class: "ml-auto", "Since {started}" }
            }
        }
    }
}

#[component]
fn ShowAdLinks(ad: Ad) -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-2",
            a { class: LINK, href: "{ad.source_url}", target: "_blank", rel: "noopener noreferrer",
                ShowIcon { name: IconName::ExternalLink, class: "size-3" }
                "Ad"
            }
            if let Some(landing) = ad.landing_url.clone() {
                a { class: LINK, href: "{landing}", target: "_blank", rel: "noopener noreferrer",
                    ShowIcon { name: IconName::Globe, class: "size-3" }
                    "{ad.landing_domain.clone().unwrap_or_else(|| \"Landing page\".to_string())}"
                }
            }
            if let Some(shop_id) = ad.shop_id.clone() {
                Link { to: Route::ShopDetail { id: shop_id }, class: "{LINK} border-primary/40 text-primary",
                    ShowIcon { name: IconName::Store, class: "size-3" }
                    "Shop"
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "ad_list_tests.rs"]
mod tests;
