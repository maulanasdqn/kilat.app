use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

const CUP: Asset = asset!("/pictures/coffee-cup.jpg");
const BEANS: Asset = asset!("/pictures/coffee-beans.jpg");
const NOTE: &str = "Example with invented brands";

const SIDE_LINKS: [(IconName, &str); 5] = [
    (IconName::Home, "Home"),
    (IconName::Megaphone, "Ads"),
    (IconName::Store, "Shops"),
    (IconName::BarChart, "Best sellers"),
    (IconName::Bookmark, "Boards"),
];
const ACTIVE_LINK: &str = "Ads";
const SORT_CHIPS: [&str; 4] = ["Running longest", "Newest", "Meta", "Google"];

#[derive(Clone, Copy, PartialEq)]
struct PreviewAd {
    brand: &'static str,
    line: &'static str,
    days: u32,
    picture: Option<Asset>,
}

const PREVIEW_ADS: [PreviewAd; 4] = [
    PreviewAd {
        brand: "Harbor Roast",
        line: "Your coffee is six months old",
        days: 94,
        picture: Some(CUP),
    },
    PreviewAd {
        brand: "Fernhill Tea",
        line: "Loose leaf tea, sent the day we pack it.",
        days: 41,
        picture: None,
    },
    PreviewAd {
        brand: "Pinecrest Roasters",
        line: "A free grinder with your first bag",
        days: 12,
        picture: None,
    },
    PreviewAd {
        brand: "Northbeam Coffee",
        line: "Roasted Monday. In your cup on Thursday.",
        days: 3,
        picture: Some(BEANS),
    },
];

#[component]
pub fn ShowAppPreview() -> Element {
    rsx! {
        div { class: "relative mx-auto flex w-full max-w-5xl flex-col items-center gap-4",
            div { class: "door-glow pointer-events-none absolute -top-16 left-1/2 h-48 w-3/4 -translate-x-1/2 rounded-full bg-brand/25 blur-3xl" }
            div { class: "relative w-full rounded-[1.75rem] border border-border bg-card/50 p-2 shadow-2xl backdrop-blur",
                div { class: "overflow-hidden rounded-[1.25rem] border border-border bg-background",
                    ShowWindowBar {}
                    div { class: "grid md:grid-cols-[12rem_1fr]",
                        ShowPreviewSide {}
                        ShowPreviewAds {}
                    }
                }
            }
            p { class: "text-sm text-muted-foreground", {NOTE} }
        }
    }
}

#[component]
fn ShowWindowBar() -> Element {
    rsx! {
        div { class: "flex items-center gap-3 border-b border-border px-4 py-3",
            div { class: "flex gap-1.5",
                for _ in 0..3 {
                    span { class: "size-2.5 rounded-full bg-muted-foreground/30" }
                }
            }
            span { class: "mx-auto rounded-full bg-muted px-6 py-1 text-xs text-muted-foreground", "kilat.app/ads" }
        }
    }
}

#[component]
fn ShowPreviewSide() -> Element {
    rsx! {
        aside { class: "hidden flex-col gap-1 border-r border-border p-3 text-left md:flex",
            for (icon, label) in SIDE_LINKS {
                span { class: if label == ACTIVE_LINK { "flex items-center gap-2.5 rounded-lg bg-muted px-3 py-2 text-sm font-medium text-foreground" } else { "flex items-center gap-2.5 rounded-lg px-3 py-2 text-sm text-muted-foreground" },
                    ShowIcon { name: icon, class: "size-4" }
                    "{label}"
                }
            }
        }
    }
}

#[component]
fn ShowPreviewAds() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4 p-4 text-left lg:p-5",
            div { class: "flex flex-wrap items-center justify-between gap-3",
                p { class: "text-lg font-semibold text-foreground", "Ads in the United States" }
                div { class: "flex flex-wrap gap-1.5",
                    for (index, chip) in SORT_CHIPS.iter().enumerate() {
                        span { class: if index == 0 { "rounded-full bg-foreground px-3 py-1 text-xs font-medium text-background" } else { "rounded-full border border-border px-3 py-1 text-xs text-muted-foreground" }, "{chip}" }
                    }
                }
            }
            div { class: "motion-stagger grid grid-cols-2 gap-3 lg:grid-cols-4",
                for ad in PREVIEW_ADS {
                    ShowPreviewCard { key: "{ad.brand}", ad }
                }
            }
        }
    }
}

#[component]
fn ShowPreviewCard(ad: PreviewAd) -> Element {
    rsx! {
        div { class: "motion-lift flex flex-col overflow-hidden rounded-xl border border-border bg-card",
            div { class: "relative h-32 lg:h-36",
                if let Some(picture) = ad.picture {
                    img { src: picture, alt: "", width: "480", height: "320", class: "size-full object-cover" }
                } else {
                    div { class: "flex size-full items-center bg-muted p-4 text-[0.9375rem] font-semibold leading-snug text-foreground", "{ad.line}" }
                }
                span { class: "absolute left-2 top-2 inline-flex items-center gap-1.5 rounded-full bg-black/70 px-2 py-0.5 text-[0.6875rem] font-medium text-white backdrop-blur",
                    span { class: "size-1.5 rounded-full bg-brand" }
                    "Live {ad.days} days"
                }
            }
            div { class: "flex flex-col gap-0.5 p-3",
                span { class: "text-xs text-muted-foreground", "{ad.brand}" }
                span { class: "line-clamp-2 text-sm font-semibold leading-snug text-foreground", "{ad.line}" }
            }
        }
    }
}
