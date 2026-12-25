use dioxus::prelude::*;

use crate::api::own_brand_calls::load_own_brands;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::format::format_noun_count;
use crate::views::own_brands::brand_mark::ShowBrandMark;
use crate::views::own_brands::brand_words::format_brand_name;
use crate::views::own_brands::OWN_BRANDS;

const LINK: &str =
    "inline-flex min-h-11 items-center text-base font-semibold text-foreground hover:underline";

#[component]
pub fn ShowBrandLink(on_open: EventHandler<()>) -> Element {
    let person = use_session().person();
    let brand = person.map(|person| person.brand).unwrap_or_default();
    let name = format_brand_name(brand.brand_name.as_deref()).to_string();
    let count = i64::try_from(brand.brand_count).unwrap_or_default();
    let count = format_noun_count(count, "brand");
    rsx! {
        Link { to: OWN_BRANDS, class: "flex min-w-0 flex-1 items-center gap-3 rounded-lg p-2 hover:bg-muted", onclick: move |_| on_open.call(()),
            ShowBrandMark { name: name.clone(), color: brand.brand_color, class: "size-9 text-base" }
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate text-base font-bold leading-6 text-foreground", "{name}" }
                span { class: "text-sm leading-5 text-muted-foreground", "{count}" }
            }
        }
    }
}

#[component]
pub fn ShowBrandAction() -> Element {
    let answer = use_api(load_own_brands);
    let answer = answer.read();
    let Some(Ok(page)) = &*answer else {
        return rsx! {};
    };
    if page.has_list() {
        return rsx! {
            div { class: "flex flex-col items-start",
                Link { to: OWN_BRANDS, class: LINK, "See all your brands" }
                if let Some(remove) = page.find_removable_open() {
                    Link { to: Route::OwnBrands { remove }, class: LINK, "Remove this brand" }
                }
            }
        };
    }
    if !page.has_place() {
        return rsx! {};
    }
    rsx! { Link { to: Route::NewBrand {}, class: LINK, "Add a brand" } }
}

#[component]
pub fn ShowBrandLine(#[props(default = true)] has_mark: bool) -> Element {
    let session = use_session();
    if !session.has_brands() {
        return rsx! {};
    }
    let brand = session.person().map(|person| person.brand);
    let brand = brand.unwrap_or_default();
    let name = format_brand_name(brand.brand_name.as_deref()).to_string();
    rsx! {
        p { class: "flex min-w-0 items-center gap-2 text-[0.9375rem] font-semibold leading-6 text-foreground",
            if has_mark {
                ShowBrandMark { name: name.clone(), color: brand.brand_color, class: "size-6 text-sm" }
            }
            span { class: "truncate", "{name}" }
        }
    }
}
