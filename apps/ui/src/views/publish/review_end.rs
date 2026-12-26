use dioxus::prelude::*;

use crate::api::plan_calls::load_plan_week;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::post_loader::TITLE;
use crate::views::publish::review_turn::format_open_count;
use crate::views::publish::review_turn::format_review_end;
use crate::views::publish::week::ShowWeekDays;

#[component]
pub fn ShowReviewEnd(planned: usize, open: usize, children: Element) -> Element {
    let mut week = use_api(|| load_plan_week(0));
    let must_get_yes = use_session().must_get_yes();
    let answer = week.read().clone();
    rsx! {
        ShowBackLink { to: Route::Publish {}, label: "Publish" }
        div { class: "flex flex-col gap-2",
            h1 { class: TITLE, "{format_review_end(planned, must_get_yes)}" }
            if let Some(line) = format_open_count(open) {
                p { class: "text-base leading-6 text-muted-foreground", "{line}" }
            }
        }
        {children}
        match answer {
            None => rsx! { ShowLoadingRows {} },
            Some(Err(error)) => rsx! { ShowErrorText { error } },
            Some(Ok(found)) => rsx! {
                ShowWeekDays { week: found, shown: 0, on_change: move |()| week.restart() }
            },
        }
    }
}
