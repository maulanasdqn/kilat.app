use dioxus::prelude::*;

use crate::api::public_settings::use_public_settings;
use crate::views::create::writer_closed::ShowWriterClosed;

use crate::api::early::use_zone_start;
use crate::api::plan_calls::build_week_path;
use crate::api::plan_calls::load_plan_week;
use crate::api::plan_types::PostWeek;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::layout::ShowAccountButton;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::own_brands::ShowBrandLine;
use crate::views::publish::due::ShowUrgentPost;
use crate::views::publish::late_card::ShowLateCard;
use crate::views::publish::late_words::format_late_title;
use crate::views::publish::late_words::split_late;
use crate::views::publish::late_words::LATE_DETAIL;
use crate::views::publish::post_loader::TITLE;
use crate::views::publish::ready::ShowReadyLine;
use crate::views::publish::round_words::format_quiet_week;
use crate::views::publish::week_rows::ShowDay;
use crate::views::publish::week_words::format_week_span;
use crate::views::publish::week_words::format_week_title;
use crate::views::week::ShowWeekCard;
use crate::views::week::ShowWeeklyLine;
use crate::views::yes::ShowAskedLine;
use crate::views::yes::ShowMissedPost;

const TURN: &str = "inline-flex min-h-11 cursor-pointer items-center text-base font-semibold \
    text-foreground hover:underline";

#[component]
pub fn ShowPublish() -> Element {
    if !use_public_settings().is_writer_open {
        return rsx! { ShowWriterClosed { title: "Publish" } };
    }
    rsx! { ShowPublishWeek {} }
}

#[component]
fn ShowPublishWeek() -> Element {
    let place = use_signal(|| 0);
    let mut week = use_api(move || load_plan_week(place()));
    use_zone_start(week, || build_week_path(0));
    let answer = week.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-3xl flex-col gap-6",
            match answer {
                None => rsx! {
                    ShowWeekHead { title: "Publish", detail: "" }
                    ShowLoadingRows {}
                },
                Some(Err(error)) => rsx! {
                    ShowWeekHead { title: "Publish", detail: "" }
                    ShowErrorText { error }
                },
                Some(Ok(week_answer)) => rsx! {
                    ShowPostWeek { week: week_answer, place, on_change: move |()| week.restart() }
                },
            }
        }
    }
}

#[component]
fn ShowWeekHead(title: String, detail: String) -> Element {
    rsx! {
        div { class: "flex items-start justify-between gap-3",
            div { class: "flex min-w-0 flex-col gap-1",
                h1 { class: TITLE, "{title}" }
                p { class: "text-base leading-6 text-muted-foreground", "{detail}" }
                div { class: "pt-2", ShowBrandLine { has_mark: false } }
            }
            ShowAccountButton {}
        }
    }
}

#[component]
fn ShowPostWeek(week: PostWeek, place: Signal<i32>, on_change: EventHandler<()>) -> Element {
    let shown = place();
    let is_quiet = shown >= 0 && use_session().is_brand_waiting();
    let (late, others) = split_late(week.due.clone());
    let has_late = shown == 0 && !is_quiet && !late.is_empty();
    let title = if has_late {
        format_late_title(late.len())
    } else if is_quiet {
        format_quiet_week(shown)
    } else {
        format_week_title(&week, shown)
    };
    let zone = format!("Times are in {} time", week.zone_name);
    let span = format_week_span(&week).unwrap_or_default();
    let (detail, zone) = if has_late {
        (LATE_DETAIL.to_string(), Some(zone))
    } else {
        (zone, None)
    };
    rsx! {
        ShowWeekHead { title, detail }
        div { class: "flex flex-wrap items-center justify-between gap-x-4",
            button { r#type: "button", class: TURN, onclick: move |_| place.set(shown - 1), "Last week" }
            p { class: "order-first w-full text-[0.9375rem] leading-6 text-muted-foreground sm:order-none sm:w-auto",
                "{span}"
                if let Some(zone) = zone { ". {zone}" }
            }
            button { r#type: "button", class: TURN, onclick: move |_| place.set(shown + 1), "Next week" }
        }
        if shown == 0 && !use_session().is_brand_waiting() {
            ShowNextSteps { week: week.clone(), late, others, on_change }
        }
        ShowWeekDays { week, shown, on_change }
    }
}

#[component]
fn ShowNextSteps(
    week: PostWeek,
    late: Vec<crate::api::post_types::Post>,
    others: Vec<crate::api::post_types::Post>,
    on_change: EventHandler<()>,
) -> Element {
    rsx! {
        if !late.is_empty() {
            ShowLateCard { posts: late }
        }
        for post in others {
            ShowUrgentPost { key: "{post.id}", post, on_change }
        }
        for post in week.missed.clone() {
            ShowMissedPost { key: "{post.id}", post, has_title: true, on_change: move |_| on_change.call(()) }
        }
        if use_session().is_owner() {
            ShowAskedLine { count: week.asked }
        }
        ShowReadyLine { count: week.ready.len() }
        ShowWeekCard { week, on_change }
        ShowWeeklyLine {}
    }
}

#[component]
pub fn ShowWeekDays(week: PostWeek, shown: i32, on_change: EventHandler<()>) -> Element {
    let is_empty = |day: &&crate::api::plan_types::PlanDay| day.planned.is_empty();
    let first_empty = week.days.iter().skip(1).find(is_empty);
    let first_empty = first_empty.map(|day| day.date.clone());
    let can_start = shown == 0 && !use_session().is_brand_waiting();
    let first_empty = first_empty.filter(|_| can_start);
    let days = week.days.iter();
    let days = days.filter(|day| shown >= 0 || !day.posted.is_empty());
    let days: Vec<_> = days.cloned().collect();
    rsx! {
        for day in days {
            ShowDay { key: "{day.date}", today: week.today.clone(), has_start: first_empty.as_ref() == Some(&day.date), day, on_change }
        }
    }
}
