use dioxus::prelude::*;

use crate::api::email_change::send_password_link;
use crate::api::safe_login::list_devices;
use crate::api::safe_login::load_second_step;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::change_email::ShowChangeEmail;
use crate::views::account::work_link::ShowWorkRow;
use crate::views::safe_login::row::ShowRow;
use crate::views::safe_login::words::format_device_count;
use crate::views::safe_login::words::format_step_row;

const LINK: &str = "inline-flex min-h-11 shrink-0 cursor-pointer items-center text-base \
    font-semibold text-foreground underline underline-offset-4";

#[component]
pub fn ShowOwnAccount() -> Element {
    let Some(person) = use_session().person() else {
        return rsx! {};
    };
    let pages = use_navigator();
    let leaving = if person.features.has_plan {
        "Your plan stops too"
    } else {
        ""
    };
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col",
            ShowBackLink { to: Route::Settings {}, label: "Settings" }
            h1 { tabindex: "-1", class: "mt-2 text-3xl font-bold tracking-tight text-foreground outline-none", "Your account" }
            div { class: "mt-6 divide-y divide-border border-y border-border",
                ShowChangeEmail { email: person.email.clone() }
                ShowPasswordRow { email: person.email }
                ShowStepRow {}
                ShowDevicesRow {}
                ShowWorkRow {}
                ShowRow { title: "Leave kilat", detail: leaving, label: "Delete my account", on_open: move |()| { pages.push(Route::LeaveAccount {}); } }
            }
        }
    }
}

#[component]
fn ShowStepRow() -> Element {
    let pages = use_navigator();
    let answer = use_api(load_second_step);
    let found = answer.read().clone();
    let Some(Ok(step)) = found.filter(|step| step.as_ref().is_ok_and(|step| step.is_open)) else {
        return rsx! {};
    };
    let label = if step.started_at.is_some() {
        "See it"
    } else {
        "Turn on"
    };
    rsx! {
        ShowRow { title: "Second step to log in", detail: format_step_row(&step), label, on_open: move |()| { pages.push(Route::SecondStepPage {}); } }
    }
}

#[component]
fn ShowDevicesRow() -> Element {
    let pages = use_navigator();
    let answer = use_api(list_devices);
    let detail = match &*answer.read() {
        Some(Ok(devices)) => format_device_count(devices.len()),
        _ => String::new(),
    };
    rsx! {
        ShowRow { title: "Devices", detail, label: "See them", on_open: move |()| { pages.push(Route::Devices {}); } }
    }
}

#[component]
fn ShowPasswordRow(email: String) -> Element {
    let toasts = use_toasts();
    let mut is_running = use_signal(|| false);
    let start = move |_| {
        let email = email.clone();
        is_running.set(true);
        spawn(async move {
            match send_password_link(email.clone()).await {
                Ok(()) => toasts.show(
                    IconName::CircleCheck,
                    format!("We sent a link to {email}. It works for one hour"),
                ),
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
            is_running.set(false);
        });
    };
    rsx! {
        div { class: "flex min-h-[4.75rem] items-center justify-between gap-4",
            h2 { class: "text-base font-semibold text-foreground", "Password" }
            button { r#type: "button", class: LINK, disabled: is_running(), onclick: start, "Set a new one" }
        }
    }
}
