use dioxus::prelude::*;

use crate::ui::long_press::ShowLongPress;

use crate::api::late_calls::load_late_posts;
use crate::api::plan_calls::delete_plan;
use crate::api::plan_calls::save_plan_time;
use crate::api::plan_types::NewTime;
use crate::api::plan_types::PlanTime;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::publish::late_words::find_new_time;
use crate::views::publish::post_loader::SECOND;

pub fn format_time_action(post: &Post) -> &'static str {
    if post.send.is_missed {
        "Choose a new day"
    } else if post.send.problem.is_some() {
        "Choose another time"
    } else if post.send.is_late {
        "Move it to a new day"
    } else if post.is_due {
        "Remind me later"
    } else {
        "Change the time"
    }
}

#[component]
pub fn ShowTimeSheet(
    post: Post,
    on_change: EventHandler<Post>,
    on_close: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let (is_due, is_missed) = (post.is_due, post.send.is_missed);
    let title = format_time_action(&post);
    let id = post.id.clone();
    let save_time = use_callback(move |time: NewTime| {
        let id = id.clone();
        attempt.start(async move {
            on_change.call(save_plan_time(&id, &time).await?);
            on_close.call(());
            Ok(())
        });
    });
    let id = post.id.clone();
    let remove = move |()| {
        let id = id.clone();
        attempt.start(async move {
            on_change.call(delete_plan(&id).await?);
            on_close.call(());
            Ok(())
        });
    };
    let on_save = move |(date, time)| save_time.call(NewTime::At { date, time });
    rsx! {
        ShowSheet { label: title, on_close,
            ShowSheetHead { title, on_close }
            ShowFastTimes { is_due, is_missed, is_running: attempt.is_running(), on_choice: move |time| save_time.call(time) }
            ShowNewTime { post, is_running: attempt.is_running(), on_save }
            ShowProblemBox { attempt }
            ShowLongPress { label: "Take it out of the plan", class: "{TEXT_LINK} rounded-md px-3 text-muted-foreground", disabled: attempt.is_running(), on_done: remove }
        }
    }
}

#[component]
fn ShowFastTimes(
    is_due: bool,
    is_missed: bool,
    is_running: bool,
    on_choice: EventHandler<NewTime>,
) -> Element {
    rsx! {
        if is_due {
            button { r#type: "button", class: SECOND, disabled: is_running, onclick: move |_| on_choice.call(NewTime::Hour), "In one hour" }
        }
        if is_due || is_missed {
            button { r#type: "button", class: SECOND, disabled: is_running, onclick: move |_| on_choice.call(NewTime::Tomorrow), "Tomorrow at this time" }
        }
    }
}

#[component]
fn ShowNewTime(post: Post, is_running: bool, on_save: EventHandler<(String, String)>) -> Element {
    let mut old = post.plan_time;
    if post.send.is_missed {
        old = old.map(|time| PlanTime {
            date: String::new(),
            ..time
        });
    }
    if post.send.is_late {
        return rsx! { ShowLateForm { id: post.id, old, is_running, on_save } };
    }
    rsx! { ShowTimeForm { time: old, is_running, on_save } }
}

#[component]
fn ShowLateForm(
    id: String,
    old: Option<PlanTime>,
    is_running: bool,
    on_save: EventHandler<(String, String)>,
) -> Element {
    let rows = use_api(load_late_posts);
    let time = match &*rows.read() {
        None => {
            return rsx! { p { role: "status", class: "text-base leading-6 text-muted-foreground", "kilat looks for a free day…" } }
        }
        Some(Ok(rows)) => find_new_time(rows, &id),
        Some(Err(_)) => None,
    };
    rsx! { ShowTimeForm { time: time.or(old), is_running, on_save } }
}

#[component]
pub fn ShowTimeForm(
    time: Option<PlanTime>,
    is_running: bool,
    on_save: EventHandler<(String, String)>,
) -> Element {
    let old = time;
    let zone = old.as_ref().map(|time| time.zone_name.clone());
    let zone = zone.unwrap_or_default();
    let (first_date, first_time) = old.map(|time| (time.date, time.time)).unwrap_or_default();
    let mut date = use_signal(|| first_date);
    let mut time = use_signal(|| first_time);
    let save = move |event: FormEvent| {
        event.prevent_default();
        on_save.call((date(), time()));
    };
    rsx! {
        form { class: "flex flex-col gap-4", onsubmit: save,
            div { class: "flex flex-wrap gap-3",
                label { class: "flex min-w-36 flex-1 flex-col gap-2 text-base font-semibold text-foreground", "Day"
                    input { class: FIELD, r#type: "date", required: true, value: "{date}", oninput: move |event| date.set(event.value()) }
                }
                label { class: "flex min-w-28 flex-1 flex-col gap-2 text-base font-semibold text-foreground", "Time"
                    input { class: FIELD, r#type: "time", required: true, value: "{time}", oninput: move |event| time.set(event.value().chars().take(5).collect()) }
                }
            }
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{zone} time" }
            ShowSubmitButton { label: "Save the time", is_running }
        }
    }
}
