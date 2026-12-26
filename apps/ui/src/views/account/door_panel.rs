use dioxus::prelude::*;

use crate::api::public_settings::use_public_settings;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::door_motion::ShowDoorBackdrop;
use crate::views::landing::find_landing_words;

const SOURCE_NAMES: [&str; 5] = [
    "Meta ads",
    "Google ads",
    "Shopify shops",
    "Best sellers",
    "Boards",
];

const VERSION_FACT: &str =
    "A brand often runs one ad in many versions. kilat shows one card for the ad and counts the versions.";
const BOARD_FACT: &str =
    "Save the ads that work on a board. Share the board with one link, and your team sees the same ads.";

const POINT_ICONS: [IconName; 4] = [
    IconName::Megaphone,
    IconName::Store,
    IconName::BarChart,
    IconName::Bookmark,
];

#[component]
pub fn ShowDoorPanel() -> Element {
    let is_writer_open = use_public_settings().is_writer_open;
    let words = find_landing_words(is_writer_open);
    rsx! {
        aside { class: "relative hidden overflow-hidden rounded-2xl border border-border bg-card lg:flex lg:flex-col lg:justify-center lg:px-14 xl:px-16",
            ShowDoorBackdrop {}
            div { class: "motion-page relative w-full max-w-xl",
                h2 { class: "max-w-lg text-5xl font-semibold leading-[1.04] tracking-[-0.04em] text-foreground", "{words.title}" }
                ShowPointRow {}
                ShowSourceStrip {}
                ShowPromiseCard { detail: words.detail, limits: words.limits }
            }
        }
    }
}

#[component]
fn ShowPointRow() -> Element {
    rsx! {
        div { class: "mt-6 flex items-center gap-3",
            div { class: "flex -space-x-2",
                for icon in POINT_ICONS {
                    span { class: "flex size-8 items-center justify-center rounded-full border-2 border-card bg-muted text-foreground",
                        ShowIcon { name: icon, class: "size-3.5" }
                    }
                }
            }
            p { class: "text-sm text-muted-foreground", "Ads, shops and best sellers in one place" }
        }
    }
}

#[component]
fn ShowSourceStrip() -> Element {
    rsx! {
        div { class: "door-marquee mt-10 overflow-hidden",
            div { class: "door-track flex w-max",
                ShowSourceNames { is_copy: false }
                ShowSourceNames { is_copy: true }
            }
        }
    }
}

#[component]
fn ShowSourceNames(is_copy: bool) -> Element {
    rsx! {
        div { class: "flex shrink-0 items-center gap-x-10 pr-10", aria_hidden: if is_copy { "true" },
            for name in SOURCE_NAMES {
                span { class: "whitespace-nowrap text-xs font-semibold uppercase tracking-[0.14em] text-muted-foreground/80", "{name}" }
            }
        }
    }
}

#[component]
fn ShowPromiseCard(detail: &'static str, limits: &'static str) -> Element {
    let facts = [
        ("Each day", "kilat checks your market", detail),
        ("One card", "for each ad", VERSION_FACT),
        ("Boards", "to share with your team", BOARD_FACT),
    ];
    rsx! {
        figure { class: "mt-10 rounded-2xl border border-border bg-background/70 p-8 shadow-sm backdrop-blur-sm",
            div { class: "grid",
                for (title, lead, text) in facts {
                    div { class: "door-slide",
                        div { class: "flex items-baseline gap-3",
                            span { class: "text-4xl font-semibold tracking-[-0.04em] text-foreground", "{title}" }
                            span { class: "text-sm text-muted-foreground", "{lead}" }
                        }
                        blockquote { class: "mt-5 text-lg leading-relaxed text-foreground", "{text}" }
                    }
                }
            }
            figcaption { class: "mt-6 flex items-center gap-3",
                span { class: "flex size-10 shrink-0 items-center justify-center rounded-full bg-brand text-black",
                    ShowIcon { name: IconName::Zap, class: "size-4 fill-current" }
                }
                p { class: "text-sm leading-snug text-muted-foreground", "{limits}" }
            }
        }
        div { class: "mt-5 flex items-center gap-1.5", aria_hidden: "true",
            for _ in facts {
                span { class: "door-step h-1.5 w-1.5 rounded-full bg-muted-foreground" }
            }
        }
    }
}
