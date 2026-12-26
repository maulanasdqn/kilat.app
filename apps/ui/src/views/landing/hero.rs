use dioxus::prelude::*;

use crate::api::public_settings::use_public_settings;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::landing::landing_words::LandingWords;
use crate::views::landing::launch_form::ShowLaunchForm;
use crate::views::landing::shop_form::ShowShopForm;
use crate::views::landing::CLOSED_DETAIL;
use crate::views::landing::CLOSED_TITLE;
use crate::views::landing::YELLOW;

const BADGE_ICONS: [IconName; 3] = [IconName::Megaphone, IconName::Store, IconName::BarChart];

const FACT_PILLS: [(IconName, &str); 3] = [
    (IconName::Globe, "7 markets"),
    (IconName::Refresh, "Checked each day"),
    (IconName::Clock, "Sorted by days live"),
];

const START_BUTTON: &str =
    "motion-press group inline-flex h-14 items-center gap-3 sm:gap-4 whitespace-nowrap rounded-full pl-5 pr-2 text-base font-semibold shadow-[0_0_48px_-10px] shadow-bolt/80 ring-1 ring-inset ring-white/30 transition-shadow hover:shadow-[0_0_64px_-8px] hover:shadow-bolt sm:pl-7 sm:text-lg";

#[component]
pub fn ShowHero(words: LandingWords, line: String, is_open: bool) -> Element {
    rsx! {
        section { class: "motion-page flex flex-col items-center text-center",
            ShowSourceBadge {}
            h1 { class: "max-w-5xl text-balance text-[2.5rem] font-semibold leading-[1.05] tracking-[-0.045em] text-foreground sm:mt-6 sm:text-5xl lg:text-6xl",
                "{words.lead} "
                span { class: "text-brand", "{words.accent}" }
            }
            p { class: "mt-4 max-w-2xl text-pretty text-[1.0625rem] leading-[1.625rem] text-muted-foreground lg:text-xl lg:leading-8", "{words.detail}" }
            div { class: "mt-6 flex w-full max-w-xl flex-col items-center",
                if is_open {
                    div { class: "w-full text-left", ShowShopForm { line } }
                } else if use_public_settings().is_launch_open {
                    ShowLaunchForm { id: "launch-top", has_title: true }
                } else {
                    ShowStartButton { is_open }
                    p { class: "mt-4 text-[0.9375rem] text-muted-foreground", "{CLOSED_TITLE}. {CLOSED_DETAIL}" }
                }
            }
            ShowFactPills {}
        }
    }
}

#[component]
pub fn ShowStartButton(is_open: bool) -> Element {
    let (route, label) = if is_open {
        (
            Route::SignUp {
                shop: String::new(),
            },
            "Show me ads in my market",
        )
    } else {
        (Route::LogIn {}, "Log in")
    };
    rsx! {
        Link { to: route, class: "{START_BUTTON} {YELLOW}",
            "{label}"
            span { class: "flex size-10 items-center justify-center rounded-full bg-black/10 transition-transform group-hover:translate-x-0.5",
                ShowIcon { name: IconName::ChevronRight, class: "size-5" }
            }
        }
    }
}

#[component]
fn ShowSourceBadge() -> Element {
    rsx! {
        div { class: "hidden items-center gap-3 rounded-full border border-border bg-card/70 py-1.5 pl-1.5 pr-4 text-sm font-medium text-foreground shadow-sm backdrop-blur sm:inline-flex",
            div { class: "flex -space-x-1.5",
                for icon in BADGE_ICONS {
                    span { class: "flex size-7 items-center justify-center rounded-full border-2 border-card bg-muted",
                        ShowIcon { name: icon, class: "size-3.5" }
                    }
                }
            }
            "Ads from the public ad libraries of Meta and Google"
        }
    }
}

#[component]
fn ShowFactPills() -> Element {
    rsx! {
        ul { class: "mt-8 flex flex-wrap justify-center gap-2.5",
            for (icon, label) in FACT_PILLS {
                li { class: "inline-flex items-center gap-2 rounded-full border border-border bg-card/50 px-4 py-2 text-[0.9375rem] font-medium text-foreground",
                    ShowIcon { name: icon, class: "size-4 text-brand" }
                    "{label}"
                }
            }
        }
    }
}

#[component]
pub fn ShowEndBand(is_open: bool) -> Element {
    rsx! {
        section { class: "relative isolate flex flex-col items-center gap-6 overflow-hidden rounded-3xl border border-border bg-card/60 px-4 py-16 sm:px-6 text-center",
            div { class: "door-glow pointer-events-none absolute -bottom-24 left-1/2 -z-10 h-48 w-3/4 -translate-x-1/2 rounded-full bg-brand/25 blur-3xl" }
            h2 { class: "max-w-2xl text-balance text-4xl font-semibold tracking-[-0.035em] text-foreground lg:text-5xl", "See what runs in your market" }
            p { class: "max-w-xl text-lg text-muted-foreground", "The ads that last, the shops behind them, and their best sellers, in one place." }
            if !is_open && use_public_settings().is_launch_open {
                div { class: "w-full max-w-xl", ShowLaunchForm { id: "launch-end" } }
            } else {
                ShowStartButton { is_open }
            }
        }
    }
}
