use dioxus::prelude::*;

use crate::api::shop_figures::CountryCount;
use crate::views::format::format_count;
use crate::views::market::use_market;

const COUNTRY_CHIP: &str = "inline-flex h-7 items-center gap-1.5 rounded-md border border-border \
    px-2.5 text-[0.9375rem] text-foreground";

#[component]
pub fn ShowAdCountries(countries: Vec<CountryCount>) -> Element {
    let known = (use_market().known)();
    let find_name = |code: &str| {
        let found = known
            .iter()
            .find(|country| country.code.eq_ignore_ascii_case(code));
        found.map_or_else(|| code.to_string(), |country| country.name.clone())
    };
    if countries.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "flex flex-col gap-2 border-t border-border pt-3",
            p { class: "text-[0.9375rem] text-muted-foreground", "Countries where kilat found the ads" }
            div { class: "flex flex-wrap gap-1.5",
                for row in countries {
                    span { key: "{row.country}", class: COUNTRY_CHIP,
                        "{find_name(&row.country)}"
                        span { class: "tabular-nums text-muted-foreground", "{format_count(row.ad_count)}" }
                    }
                }
            }
        }
    }
}
