use dioxus::prelude::*;

use crate::api::session::use_session;
use crate::route::Route;
use crate::views::own_brands::brand_words::format_brand_name;
use crate::views::own_brands::brand_words::format_wait_note;
use crate::views::own_brands::OWN_BRANDS;

const LINK: &str = "inline-flex min-h-11 items-center text-base font-semibold text-foreground \
    underline underline-offset-4";

fn has_own_words(route: &Route) -> bool {
    matches!(
        route,
        Route::OwnBrands { .. }
            | Route::BrandChoice {}
            | Route::BrandPlans {}
            | Route::NewBrand {}
            | Route::Plans {}
            | Route::Paid {}
    )
}

#[component]
pub fn ShowWaitNote() -> Element {
    let session = use_session();
    let route = use_route::<Route>();
    if !session.is_brand_waiting() || has_own_words(&route) {
        return rsx! {};
    }
    let person = session.person();
    let brand = person.map(|person| person.brand).unwrap_or_default();
    let (name, line) = (brand.brand_name, format_wait_note(brand.limit));
    let name = format_brand_name(name.as_deref()).to_string();
    let can_choose = session.can_choose_plan();
    rsx! {
        div { role: "status", class: "mx-auto mb-6 flex w-full max-w-2xl flex-col rounded-lg bg-muted px-4 pb-2 pt-4",
            p { class: "break-words text-lg font-bold leading-[1.5625rem] text-foreground", "{name} waits" }
            p { class: "text-base leading-6 text-muted-foreground", "{line}" }
            div { class: "flex flex-wrap gap-x-6",
                Link { to: OWN_BRANDS, class: LINK, "Your brands" }
                if can_choose {
                    Link { to: Route::Plans {}, class: LINK, "See the plans" }
                }
            }
        }
    }
}
