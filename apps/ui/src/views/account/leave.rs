use dioxus::prelude::*;

use crate::ui::long_press::ShowLongPress;

use crate::api::left_account::delete_account;
use crate::api::left_account::load_leaving;
use crate::api::left_account::Leaving;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::browser::move_to_field;
use crate::browser::wait_for_millis;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowPasswordField;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::TEXT_LINK;
use crate::views::account::leave_words::build_leave_problem;
use crate::views::account::leave_words::format_end;
use crate::views::account::leave_words::format_left_days;
use crate::views::account::leave_words::format_slow_note;
use crate::views::account::leave_words::list_leave_rows;
use crate::views::account::work_link::ShowWorkLink;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowSplashScreen;
use crate::views::plan::BUTTON;
use crate::views::plan::OUTLINE;
use crate::views::ShowDoor;

const RENDER_MILLIS: u32 = 80;
const LEAVE_FORM: &str = "leave-form";
const SLOW_MILLIS: u32 = 2_000;
const TEXT: &str = "text-base leading-6 text-muted-foreground";
const BACK: &str = "-my-2.5 mb-2 inline-flex h-11 items-center self-start text-base \
    font-semibold text-foreground hover:underline";
const LINK: &str = "inline-flex min-h-11 items-center text-base font-semibold text-foreground \
    underline underline-offset-4";

fn submit_leave_form() {
    let script = format!("document.getElementById('{LEAVE_FORM}')?.requestSubmit()");
    document::eval(&script);
}

fn show_password() {
    spawn(async move {
        wait_for_millis(RENDER_MILLIS).await;
        move_to_field("password");
    });
}

async fn send_delete(password: String) -> Result<(), Problem> {
    let deleted = delete_account(password).await;
    if deleted.is_err() {
        show_password();
    }
    deleted.map_err(build_leave_problem)
}

#[component]
pub fn ShowLeaveAccount() -> Element {
    let done = use_signal(|| None::<String>);
    if let Some(last_day) = done() {
        return rsx! { ShowLeaveDone { last_day } };
    }
    match (use_session().visit)() {
        Visit::Loading => rsx! { ShowSplashScreen {} },
        Visit::Visitor => rsx! { ShowDoor {} },
        Visit::Failed(error) => rsx! { ShowLeaveError { error } },
        Visit::Person(_) => rsx! { ShowLeaving { done } },
    }
}

#[component]
fn ShowLeaveError(error: crate::api::client::ApiError) -> Element {
    rsx! { div { class: "mx-auto max-w-xl p-6", ShowErrorCard { error } } }
}

#[component]
fn ShowLeaveDone(last_day: String) -> Element {
    rsx! {
        ShowAccountFrame {
            title: "You deleted your account",
            detail: "You can bring it back until {last_day}. Log in with the same email and password to do that",
            actions: rsx! {
                Link { to: Route::Dashboard {}, class: TEXT_LINK, "Go to the first page" }
            },
        }
    }
}

#[component]
fn ShowLeaving(done: Signal<Option<String>>) -> Element {
    let answer = use_api(load_leaving);
    let found = answer.read().clone();
    match found {
        Some(Ok(leaving)) => rsx! { ShowLeaveForm { leaving, done } },
        Some(Err(error)) => rsx! { ShowLeaveError { error } },
        None => rsx! { ShowSplashScreen {} },
    }
}

#[component]
fn ShowLeaveForm(leaving: Leaving, done: Signal<Option<String>>) -> Element {
    let session = use_session();
    let attempt = use_attempt();
    let password = use_signal(String::new);
    let mut is_asked = use_signal(|| false);
    let last_day = leaving.last_day.clone();
    let note = format_slow_note(&leaving);
    let start = move |event: FormEvent| {
        event.prevent_default();
        if !is_asked() {
            is_asked.set(true);
            return show_password();
        }
        let (mut done, last_day) = (done, last_day.clone());
        attempt.start(async move {
            send_delete(password()).await?;
            let _ = session.close().await;
            done.set(Some(last_day));
            Ok(())
        });
    };
    rsx! {
        document::Title { "Delete your account | kilat" }
        main { class: "mx-auto flex min-h-dvh w-full max-w-md flex-col px-4 pt-4 sm:pt-10",
            form { id: LEAVE_FORM, method: "post", class: "motion-page flex flex-1 flex-col sm:flex-none", onsubmit: start,
                div { class: "flex flex-1 flex-col gap-6 pb-6 sm:flex-none",
                    ShowLeaveTitle { last_day: leaving.last_day.clone() }
                    ShowLeaveRows { leaving }
                    ShowWorkLink {}
                    ShowProblemBox { attempt }
                    if is_asked() {
                        ShowPasswordField { password, autocomplete: "current-password", is_box: true }
                    }
                }
                ShowLeaveActions { is_running: attempt.is_running(), note }
            }
        }
    }
}

#[component]
fn ShowLeaveTitle(last_day: String) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            Link { to: Route::OwnAccount {}, class: BACK, "Back" }
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "Delete your account?" }
            p { class: TEXT, "You can bring it back until {last_day}" }
        }
    }
}

#[component]
fn ShowSlowNote(note: &'static str) -> Element {
    let is_slow = use_resource(|| wait_for_millis(SLOW_MILLIS));
    rsx! {
        p { role: "status", class: "{TEXT} empty:hidden", if is_slow().is_some() { "{note}" } }
    }
}

#[component]
fn ShowLeaveActions(is_running: bool, note: &'static str) -> Element {
    rsx! {
        ShowActionBar {
            if is_running { ShowSlowNote { note } }
            ShowMainPart {
                Link { to: Route::OwnAccount {}, class: BUTTON, "Keep my account" }
                ShowLongPress { label: "Delete my account", class: "{OUTLINE} rounded-md px-3", disabled: is_running, on_done: move |()| submit_leave_form() }
            }
        }
    }
}

#[component]
fn ShowLeaveRows(leaving: Leaving) -> Element {
    let rows = list_leave_rows(&leaving);
    let plan = leaving.plan;
    let can_stop = plan.is_some_and(|plan| !plan.is_ending);
    rsx! {
        dl { class: "flex flex-col divide-y divide-border rounded-lg bg-muted px-4",
            for [name, text] in rows {
                div { key: "{name}", class: "flex items-center justify-between gap-4 py-3 text-base leading-6 text-foreground",
                    dt { "{name}" }
                    dd { class: "text-right font-semibold", "{text}" }
                }
            }
        }
        p { class: "text-base leading-6 text-foreground/85", "{format_end(&leaving)}" }
        if let Some(line) = plan.and_then(format_left_days) {
            div { class: "flex flex-col items-start",
                p { class: TEXT, "{line}" }
                if can_stop {
                    Link { to: Route::CancelPlan {}, class: LINK, "Stop the plan only" }
                }
            }
        }
    }
}
