use dioxus::prelude::*;

use crate::layout::ShowAccountButton;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ads::build_rival_route;
use crate::views::home_search::ShowHomeSearch;
use crate::views::list_query::ListQuery;

const MOST_CHIPS: usize = 5;
const CHIP: &str =
    "motion-press inline-flex h-10 max-w-56 items-center gap-2 rounded-full border border-border bg-card/70 pl-1.5 pr-4 text-[0.9375rem] font-medium text-foreground transition-colors hover:bg-muted";

#[component]
pub fn ShowHomeTop(is_large: bool) -> Element {
    let (row, title) = if is_large {
        (
            "lg:justify-center lg:pt-12",
            "lg:text-5xl lg:tracking-[-0.035em]",
        )
    } else {
        ("", "lg:text-4xl")
    };
    rsx! {
        div { class: "relative isolate flex items-center justify-between gap-4 {row}",
            if is_large {
                div { class: "door-glow pointer-events-none absolute left-1/2 top-0 -z-10 hidden h-56 w-[36rem] max-w-full -translate-x-1/2 rounded-full bg-brand/10 blur-3xl lg:block" }
            }
            div { class: "motion-page flex min-w-0 flex-col items-center gap-5",
                if is_large {
                    span { class: "hidden size-16 items-center justify-center rounded-2xl bg-bolt text-[#141414] shadow-[0_0_40px_-12px] shadow-bolt lg:flex",
                        ShowIcon { name: IconName::Zap, class: "size-8 fill-current" }
                    }
                }
                h1 { tabindex: "-1", class: "truncate text-3xl font-semibold leading-11 tracking-tight text-foreground outline-none lg:leading-tight {title}", "Welcome." }
            }
            ShowAccountButton {}
        }
    }
}

#[component]
pub fn ShowHomeFind(brands: Vec<String>) -> Element {
    let chips: Vec<String> = brands.into_iter().take(MOST_CHIPS).collect();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col items-center gap-4",
            div { class: "w-full", ShowHomeSearch {} }
            if !chips.is_empty() {
                div { class: "flex flex-wrap justify-center gap-2",
                    for brand in chips {
                        ShowBrandChip { key: "{brand}", brand }
                    }
                    Link { to: Route::Brands { list: ListQuery::default() }, class: CHIP,
                        span { class: "flex size-7 items-center justify-center rounded-full bg-muted text-muted-foreground",
                            ShowIcon { name: IconName::Users, class: "size-3.5" }
                        }
                        "All brands"
                    }
                }
            }
        }
    }
}

#[component]
fn ShowBrandChip(brand: String) -> Element {
    let first = brand
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    rsx! {
        Link { to: build_rival_route(&brand), class: CHIP,
            span { class: "flex size-7 shrink-0 items-center justify-center rounded-full bg-brand/15 text-xs font-semibold text-brand", "{first}" }
            span { class: "truncate", "{brand}" }
        }
    }
}
