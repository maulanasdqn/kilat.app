use dioxus::prelude::*;

use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::landing::facts::SOURCES_ID;
use crate::views::landing::price::PRICE_ID;
use crate::views::landing::steps::STEPS_ID;
use crate::views::landing::YELLOW;

const NAV_LINK: &str =
    "hidden rounded-full px-3 py-2 text-[0.9375rem] font-medium text-muted-foreground transition-colors hover:text-foreground md:inline-flex";
const GHOST_PILL: &str =
    "motion-press inline-flex h-10 items-center whitespace-nowrap rounded-full border border-border bg-card/60 px-4 sm:px-5 text-[0.9375rem] font-semibold text-foreground transition-colors hover:bg-muted";
const FULL_PILL: &str =
    "motion-press inline-flex h-10 items-center whitespace-nowrap rounded-full bg-foreground px-4 sm:px-5 text-[0.9375rem] font-semibold text-background transition-opacity hover:opacity-85";

#[component]
pub fn ShowTopBar(has_prices: bool, is_open: bool) -> Element {
    rsx! {
        header { class: "sticky top-0 z-30 border-b border-transparent bg-background/70 backdrop-blur-xl",
            div { class: "mx-auto flex h-18 w-full max-w-6xl items-center justify-between gap-4 px-5 lg:px-8",
                div { class: "flex items-center gap-8",
                    ShowLandingLogo {}
                    nav { aria_label: "Main", class: "flex items-center gap-1",
                        a { href: "#{STEPS_ID}", class: NAV_LINK, "How it works" }
                        if has_prices {
                            a { href: "#{PRICE_ID}", class: NAV_LINK, "Price" }
                        }
                        a { href: "#{SOURCES_ID}", class: NAV_LINK, "Sources" }
                    }
                }
                div { class: "flex items-center gap-2",
                    Link { to: Route::LogIn {}, class: if is_open { GHOST_PILL } else { FULL_PILL }, "Log in" }
                    if is_open {
                        Link { to: Route::SignUp { shop: String::new() }, class: FULL_PILL, "Start now" }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowLandingLogo() -> Element {
    rsx! {
        div { class: "flex items-center gap-2.5 text-xl font-semibold tracking-[-0.02em] text-foreground",
            span { class: "flex size-8 items-center justify-center rounded-lg {YELLOW}",
                ShowIcon { name: IconName::Zap, class: "size-4 fill-current" }
            }
            "kilat"
        }
    }
}
