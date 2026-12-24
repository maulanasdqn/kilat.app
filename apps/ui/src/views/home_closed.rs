use dioxus::prelude::*;

use crate::api::brand_types::ProductsWeek;
use crate::route::Route;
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
            Link { to: Route::Plans {}, class: "flex min-h-13 items-center justify-center rounded-lg bg-primary px-4 text-base font-semibold text-primary-foreground hover:bg-primary/85", "See the plans" }
        }
    }
}
