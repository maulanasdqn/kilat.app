use dioxus::prelude::*;

use crate::api::session::use_api;
use crate::api::work_calls::load_work_count;
use crate::route::Route;
use crate::views::format::format_noun_count;
use crate::views::safe_login::row::ShowRow;

fn use_post_count() -> Option<i64> {
    let answer = use_api(load_work_count);
    let found = answer.read().clone();
    let count = found?.ok()?.posts;
    Some(count).filter(|count| *count > 0)
}

#[component]
pub fn ShowWorkRow() -> Element {
    let pages = use_navigator();
    let Some(count) = use_post_count() else {
        return rsx! {};
    };
    rsx! {
        ShowRow { title: "Your work", detail: format_noun_count(count, "post"), label: "Download", on_open: move |()| { pages.push(Route::OwnWork {}); } }
    }
}

#[component]
pub fn ShowWorkLink() -> Element {
    if use_post_count().is_none() {
        return rsx! {};
    }
    rsx! {
        Link { to: Route::OwnWork {}, class: "inline-flex min-h-11 items-center self-start text-base font-semibold text-foreground underline underline-offset-4", "Download my work" }
    }
}
