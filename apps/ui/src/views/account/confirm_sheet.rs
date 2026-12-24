use dioxus::prelude::*;

use crate::api::account_calls::send_confirm_link;
use crate::api::account_calls::update_email;
use crate::api::session::use_session;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowEmailField;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;

const WIDE: &str = "min-h-[52px] w-full cursor-pointer rounded-lg text-base font-semibold disabled:cursor-default disabled:opacity-60";

#[component]
pub fn ShowConfirmSheet(name: String, on_close: EventHandler<()>) -> Element {
    let session = use_session();
    let mut note = use_signal(String::new);
    let mut is_changing = use_signal(|| false);
    let email = session
        .person()
        .map(|person| person.email)
        .unwrap_or_default();
    rsx! {
        div { class: "fixed inset-0 z-50 m-0 flex items-end justify-center bg-black/60 sm:items-center", onclick: move |_| on_close.call(()),
            div { class: "flex max-h-[90dvh] w-full flex-col gap-3 overflow-y-auto rounded-t-2xl bg-background px-5 pb-6 pt-7 sm:max-w-md sm:rounded-2xl sm:border sm:border-border", role: "dialog", aria_label: "One step before we follow {name}", aria_modal: true,
                onclick: move |event| event.stop_propagation(),
                h2 { class: "break-words text-2xl font-bold tracking-tight text-foreground", "One step before we follow {name}" }
                p { class: "break-words text-base leading-6 text-muted-foreground", "Open the link that we sent to {email}. Then kilat follows {name} for you" }
                p { role: "status", class: "text-base font-semibold text-foreground empty:hidden", "{note}" }
                if is_changing() {
                    ShowEmailForm { on_done: move |text| { note.set(text); is_changing.set(false); } }
                } else {
                    ShowSendAgain { on_done: move |text| note.set(text) }
                    button { r#type: "button", class: "{WIDE} border border-foreground/40 text-foreground hover:bg-muted", onclick: move |_| { note.set(String::new()); is_changing.set(true); }, "Use a different email" }
                }
                button { r#type: "button", class: TEXT_LINK, onclick: move |_| on_close.call(()), "Close" }
            }
        }
    }
}

#[component]
fn ShowSendAgain(on_done: EventHandler<String>) -> Element {
    let mut is_running = use_signal(|| false);
    let start = move |_| {
        is_running.set(true);
        spawn(async move {
            let text = match send_confirm_link().await {
                Ok(()) => "We sent the link again".to_string(),
                Err(error) => error.to_string(),
            };
            is_running.set(false);
            on_done.call(text);
        });
    };
    rsx! {
        button { r#type: "button", class: "{WIDE} mt-2 bg-primary text-primary-foreground hover:bg-primary/85", disabled: is_running(), onclick: start, "Send the link again" }
    }
}

#[component]
fn ShowEmailForm(on_done: EventHandler<String>) -> Element {
    let session = use_session();
    let email = use_signal(String::new);
    let attempt = use_attempt();
    let start = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(async move {
            let person = update_email(email().trim().to_string()).await?;
            session.open(person);
            on_done.call("We sent the link to the new email".to_string());
            Ok(())
        });
    };
    rsx! {
        form { class: "mt-2 flex flex-col gap-3", onsubmit: start,
            ShowProblemBox { attempt }
            ShowEmailField { email }
            ShowSubmitButton { label: "Send the link to this email", is_running: attempt.is_running() }
        }
    }
}
