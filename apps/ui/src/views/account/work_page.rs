use dioxus::prelude::*;

use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::work_calls::load_work_size;
use crate::api::work_calls::send_work_link;
use crate::api::work_calls::WorkSize;
use crate::api::work_calls::WORK_FILE;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::account::work_words::format_size_line;
use crate::views::account::work_words::format_work_line;
use crate::views::account::work_words::list_work_rows;
use crate::views::format::format_count;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::has_mouse;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;

const SMALL: &str = "text-[0.9375rem] leading-[1.375rem] text-muted-foreground";

#[component]
pub fn ShowWork() -> Element {
    let person = use_session().person();
    let brand = person.and_then(|person| person.brand.brand_name);
    let line = format_work_line(&brand.unwrap_or_default());
    let answer = use_api(load_work_size);
    let found = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            div { class: "flex flex-col",
                ShowBackLink { to: Route::OwnAccount {}, label: "Back" }
                h1 { tabindex: "-1", class: "{TITLE} mt-2 outline-none", "Your work is yours" }
                p { class: "mt-1 break-words text-base leading-6 text-muted-foreground", "{line}" }
            }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! {
                    p { class: "text-base leading-6 text-foreground", "You have no posts yet" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(size)) => rsx! {
                    ShowWorkSize { size }
                    ShowWorkActions { can_mail: size.can_mail }
                },
            }
        }
    }
}

#[component]
fn ShowWorkSize(size: WorkSize) -> Element {
    rsx! {
        dl { class: "divide-y divide-border border-y border-border",
            for (label, count) in list_work_rows(&size) {
                div { key: "{label}", class: "flex min-h-14 items-center justify-between gap-4 text-base text-foreground",
                    dt { "{label}" }
                    dd { class: "font-semibold", "{format_count(count)}" }
                }
            }
        }
        div { class: "flex flex-col gap-2",
            p { class: SMALL, "{format_size_line(size.bytes)}" }
            if size.carousels > 0 {
                p { class: SMALL, "Open a carousel to save its cards" }
            }
        }
    }
}

#[component]
fn ShowWorkActions(can_mail: bool) -> Element {
    let mut is_computer = use_signal(|| false);
    use_future(move || async move {
        is_computer.set(has_mouse().await);
    });
    let email = use_session().person().map(|person| person.email);
    let email = email.unwrap_or_default();
    let attempt = use_attempt();
    let mut is_sent = use_signal(|| false);
    let start = move |_| {
        attempt.start(async move {
            send_work_link().await?;
            is_sent.set(true);
            Ok(())
        });
    };
    let device = if is_computer() { "computer" } else { "phone" };
    let is_mail_first = can_mail && !is_computer() && !is_sent();
    let look = if is_mail_first {
        format!("{TEXT_LINK} underline underline-offset-4")
    } else {
        MAIN.to_string()
    };
    rsx! {
        ShowProblemBox { attempt }
        if is_sent() {
            p { role: "status", class: "break-words rounded-lg bg-muted p-4 text-base leading-6 text-foreground", "We sent the link to {email}. Open it on your computer" }
        }
        ShowActionBar {
            ShowMainPart {
                if is_mail_first {
                    button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: start, "Email me the link" }
                }
                a { href: WORK_FILE, class: "{look}", download: "", "Download it on this {device}" }
            }
        }
    }
}
