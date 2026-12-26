use dioxus::prelude::*;

use crate::api::public_settings::use_public_settings;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::landing::find_landing_words;

const DOT_FIELD: &str =
    "background-image: radial-gradient(currentColor 1.1px, transparent 1.3px); \
    background-size: 13px 13px; \
    mask-image: radial-gradient(circle at 50% 50%, black 20%, transparent 68%); \
    -webkit-mask-image: radial-gradient(circle at 50% 50%, black 20%, transparent 68%);";

const SOURCE_NAMES: [&str; 5] = [
    "Meta ads",
    "Google ads",
    "Shopify shops",
    "Best sellers",
    "Boards",
];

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
            div { class: "pointer-events-none absolute -bottom-72 -right-48 size-[52rem] rounded-full text-muted-foreground/35", style: DOT_FIELD }
            div { class: "pointer-events-none absolute -right-40 -top-56 size-[36rem] rounded-full bg-brand/10 blur-3xl" }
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
        div { class: "mt-10 flex flex-wrap items-center gap-x-6 gap-y-3",
            for name in SOURCE_NAMES {
                span { class: "text-xs font-semibold uppercase tracking-[0.14em] text-muted-foreground/80", "{name}" }
            }
        }
    }
}

#[component]
fn ShowPromiseCard(detail: &'static str, limits: &'static str) -> Element {
    rsx! {
        figure { class: "mt-10 rounded-2xl border border-border bg-background/70 p-8 shadow-sm backdrop-blur-sm",
            div { class: "flex items-baseline gap-3",
                span { class: "text-4xl font-semibold tracking-[-0.04em] text-foreground", "Each day" }
                span { class: "text-sm text-muted-foreground", "kilat checks your market" }
            }
            blockquote { class: "mt-5 text-lg leading-relaxed text-foreground", "{detail}" }
            figcaption { class: "mt-6 flex items-center gap-3",
                span { class: "flex size-10 shrink-0 items-center justify-center rounded-full bg-brand text-black",
                    ShowIcon { name: IconName::Zap, class: "size-4 fill-current" }
                }
                p { class: "text-sm leading-snug text-muted-foreground", "{limits}" }
            }
        }
    }
}
