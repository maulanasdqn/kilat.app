use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::SetupStep;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::market::BRAND_PATH;

const LINE: &str = "flex w-full flex-col items-start gap-1 border-b border-border py-4 text-left \
    outline-none focus-visible:ring-2 focus-visible:ring-ring";

#[component]
pub fn ShowFactsLine(count: String) -> Element {
    let post = String::new();
    let look = if count.is_empty() {
        "underline underline-offset-4"
    } else {
        ""
    };
    let value = if count.is_empty() {
        "Add a fact".to_string()
    } else {
        count
    };
    rsx! {
        Link { to: Route::BrandFacts { post }, class: LINE,
            span { class: "text-[0.9375rem] leading-5 text-muted-foreground", "Facts for your posts" }
            span { class: "text-[1.0625rem] font-semibold leading-6 text-foreground {look}", "{value}" }
        }
    }
}

#[component]
pub fn ShowFactOffer(id: String) -> Element {
    let can_write = use_session().can_write();
    let brand = use_api(|| fetch_json::<Brand>(BRAND_PATH));
    let has_few = matches!(&*brand.read(), Some(Ok(brand))
        if brand.details.step == SetupStep::Done && brand.details.facts.has_few());
    if !has_few || !can_write {
        return rsx! {};
    }
    rsx! {
        Link { to: Route::BrandFacts { post: id }, class: "inline-flex min-h-11 items-center self-start text-base leading-6 text-foreground underline underline-offset-4", "Add a fact, and your next post says more" }
    }
}
