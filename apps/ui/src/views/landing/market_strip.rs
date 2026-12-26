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
        div { class: "flex flex-col items-center gap-4",
            p { class: "text-[0.9375rem] text-muted-foreground", "The markets you can look in" }
            ul { class: "flex flex-wrap justify-center gap-x-8 gap-y-2",
                for name in MARKETS {
                    li { class: "whitespace-nowrap text-lg font-semibold tracking-[-0.02em] text-muted-foreground lg:text-xl", "{name}" }
                }
            }
        }
    }
}
