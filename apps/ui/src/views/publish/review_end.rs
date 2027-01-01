use dioxus::prelude::*;

use crate::api::plan_calls::load_plan_week;
use crate::api::plan_types::PostWeek;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::post_loader::TITLE;
use crate::views::publish::review_turn::format_open_count;
use crate::views::publish::review_turn::format_review_end;
use crate::views::publish::review_turn::ReviewEnd;
use crate::views::publish::week::ShowWeekDays;

const PLAN_LINK: &str =
    "min-h-11 text-base font-medium text-foreground underline underline-offset-4";

fn has_week_plans(week: &PostWeek) -> bool {
    week.days.iter().any(|day| !day.planned.is_empty())
}

#[component]
pub fn ShowReviewEnd(
    planned: usize,
    open: usize,
    on_plan_later: EventHandler<()>,
    children: Element,
) -> Element {
    let mut week = use_api(|| load_plan_week(0));
    let answer = week.read().clone();
    let found = answer.as_ref().and_then(|found| found.as_ref().ok());
    let end = ReviewEnd {
        planned,
        open,
        must_get_yes: use_session().must_get_yes(),
        has_week_plans: found.is_some_and(has_week_plans),
    };
    let action = if open == 1 { "Plan it" } else { "Plan them" };
    rsx! {
        ShowBackLink { to: Route::Publish {}, label: "Publish" }
        div { class: "flex flex-col gap-2",
            h1 { class: TITLE, "{format_review_end(end)}" }
            if let Some(line) = format_open_count(open) {
                div { class: "flex flex-wrap items-center gap-x-3 gap-y-1",
                    p { class: "text-base leading-6 text-muted-foreground", "{line}" }
                    button { r#type: "button", class: PLAN_LINK, onclick: move |_| on_plan_later.call(()), "{action}" }
                }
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
