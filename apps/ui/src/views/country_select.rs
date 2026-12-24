use dioxus::prelude::*;

use crate::views::market::use_market;

#[component]
pub fn ShowCountrySelect(country: Signal<String>) -> Element {
    let known = (use_market().known)();
    rsx! {
        select { class: "h-11 rounded-md border border-border bg-background px-3 text-sm text-foreground outline-none focus:border-primary/50", aria_label: "Country of the ads", value: "{country}", onchange: move |event| country.set(event.value()),
            option { value: "", "Choose a country" }
            for found in known {
                option { key: "{found.code}", value: "{found.code}", selected: country() == found.code, "{found.name}" }
            }
        }
    }
}
