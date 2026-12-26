use dioxus::prelude::*;

const MARKETS: [&str; 7] = [
    "United States",
    "Canada",
    "European Union",
    "United Kingdom",
    "Australia",
    "New Zealand",
    "Indonesia",
];

#[component]
pub fn ShowMarketStrip() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-6",
            p { class: "text-[0.9375rem] text-muted-foreground", "The markets you can look in" }
            div { class: "door-marquee w-full overflow-hidden",
                div { class: "door-track flex w-max",
                    ShowMarketNames { is_copy: false }
                    ShowMarketNames { is_copy: true }
                }
            }
        }
    }
}

#[component]
fn ShowMarketNames(is_copy: bool) -> Element {
    rsx! {
        div { class: "flex shrink-0 items-center gap-14 pr-14", aria_hidden: if is_copy { "true" },
            for name in MARKETS {
                span { class: "whitespace-nowrap text-2xl font-semibold tracking-[-0.03em] text-muted-foreground/60 lg:text-3xl", "{name}" }
            }
        }
    }
}
