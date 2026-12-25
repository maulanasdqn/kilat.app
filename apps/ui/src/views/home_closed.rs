use dioxus::prelude::*;

use crate::api::brand_types::ProductsWeek;
use crate::views::load_state::ShowPlansLink;
use crate::views::week_words::format_products_title;

#[component]
pub fn ShowClosedAds(week: ProductsWeek) -> Element {
    if week.total == 0 {
        return rsx! {};
    }
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-xl font-bold text-foreground", "{format_products_title(&week)}" }
                p { class: "text-base leading-6 text-foreground/80", "With a plan, you see them today" }
            }
            ShowPlansLink {}
        }
    }
}
