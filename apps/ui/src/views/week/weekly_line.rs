use dioxus::prelude::*;

use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::weekly_calls::load_weekly;
use crate::route::Route;
use crate::views::week::weekly_words::format_line;

#[component]
pub fn ShowWeeklyLine() -> Element {
    if !use_session().can_write() {
        return rsx! {};
    }
    rsx! { ShowLoadedLine {} }
}

#[component]
fn ShowLoadedLine() -> Element {
    let found = use_api(load_weekly);
    let Some(Ok(weekly)) = found.read().clone() else {
        return rsx! {};
    };
    if weekly.is_plan_over() && !weekly.is_on {
        return rsx! {};
    }
    let (title, detail) = format_line(&weekly);
    let label = if weekly.is_on { "Change" } else { "See how" };
    rsx! {
        div { class: "flex min-h-14 items-center justify-between gap-4 rounded-lg bg-muted px-4 py-3",
            div { class: "min-w-0",
                p { class: "text-base font-semibold leading-6 text-foreground", "{title}" }
                p { class: "text-[0.9375rem] leading-[1.375rem] text-foreground/80", "{detail}" }
            }
            Link { to: Route::Weekly {}, class: "inline-flex min-h-11 shrink-0 items-center text-base font-semibold text-foreground hover:underline", aria_label: "{label}. {title}", "{label}" }
        }
    }
}
