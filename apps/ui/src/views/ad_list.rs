use dioxus::prelude::*;

use crate::api::types::Ad;
use crate::ui::badge::Badge;
use crate::ui::badge::BadgeVariant;
use crate::ui::card::Card;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::views::format::format_source;
use crate::views::format::format_time;

const IMAGE_PREFIX: &str = "https://tpc.googlesyndication.com/";

fn is_image_body(body: &str) -> bool {
    body.starts_with(IMAGE_PREFIX)
}

#[component]
pub fn AdGrid(ads: Vec<Ad>) -> Element {
    rsx! {
        div { class: "grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3",
            for ad in ads {
                AdCard { key: "{ad.id}", ad }
            }
        }
    }
}

#[component]
fn AdCard(ad: Ad) -> Element {
    let brand = ad
        .brand
        .clone()
        .unwrap_or_else(|| "Unknown brand".to_string());
    let body = ad.body.clone().unwrap_or_default();
    let industry = ad.industry.clone().unwrap_or_default();
    rsx! {
        Card { class: "flex flex-col gap-3 p-4 animate-in fade-in duration-300",
            div { class: "flex items-center justify-between gap-2",
                p { class: "truncate text-sm font-semibold text-foreground", title: "{brand}", "{brand}" }
                Badge { variant: BadgeVariant::Secondary, "{format_source(&ad.source)}" }
            }
            p { class: "line-clamp-2 text-sm font-medium text-foreground", "{ad.title}" }
            AdBody { body }
            div { class: "mt-auto flex flex-wrap items-center gap-2 text-xs text-muted-foreground",
                if ad.video_url.is_some() {
                    Badge { variant: BadgeVariant::Default, Icon { name: IconName::Play, class: "size-3" } "Video" }
                }
                if !industry.is_empty() {
                    span { "{industry}" }
                }
                span { class: "ml-auto", "{format_time(&ad.created_at)}" }
            }
            AdLinks { ad: ad.clone() }
        }
    }
}

#[component]
fn AdBody(body: String) -> Element {
    if body.is_empty() {
        return rsx! {};
    }
    if is_image_body(&body) {
        return rsx! {
            img { class: "max-h-48 w-full rounded-md border border-border object-contain", src: "{body}", alt: "", loading: "lazy", referrerpolicy: "no-referrer" }
        };
    }
    rsx! {
        p { class: "line-clamp-4 whitespace-pre-line text-xs leading-relaxed text-muted-foreground", "{body}" }
    }
}

#[component]
fn AdLinks(ad: Ad) -> Element {
    let link = "inline-flex items-center gap-1 rounded-md border border-border px-2 py-1 text-xs text-muted-foreground hover:bg-muted hover:text-foreground";
    rsx! {
        div { class: "flex flex-wrap gap-2",
            a { class: link, href: "{ad.source_url}", target: "_blank", rel: "noopener noreferrer",
                Icon { name: IconName::ExternalLink, class: "size-3" }
                "Ad"
            }
            if let Some(landing) = ad.landing_url.clone() {
                a { class: link, href: "{landing}", target: "_blank", rel: "noopener noreferrer",
                    Icon { name: IconName::Globe, class: "size-3" }
                    "Landing page"
                }
            }
            if let Some(video) = ad.video_url.clone() {
                a { class: link, href: "{video}", target: "_blank", rel: "noopener noreferrer",
                    Icon { name: IconName::Play, class: "size-3" }
                    "Video"
                }
            }
        }
    }
}
