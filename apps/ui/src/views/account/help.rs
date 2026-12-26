use dioxus::prelude::*;

use crate::api::public_settings::use_public_settings;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::account::help_answers::ShowQuickAnswers;
use crate::views::account::help_form::ShowHelpForm;
use crate::views::publish::TITLE;

#[component]
pub fn ShowHelp(from: String) -> Element {
    let mut is_sent = use_signal(|| false);
    let email = use_session().person().map(|person| person.email);
    let email = email.unwrap_or_default();
    let support = use_public_settings().support_email;
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col",
            ShowBackLink { to: Route::Dashboard {}, label: "Back" }
            h1 { tabindex: "-1", class: "{TITLE} mb-5 mt-2 outline-none", "What do you need?" }
            ShowQuickAnswers { from: from.clone() }
            if is_sent() {
                ShowSentNote { email, on_new: move |()| is_sent.set(false) }
            } else if let Some(support) = support {
                ShowHelpForm { from, email, support, on_sent: move |()| is_sent.set(true) }
            }
        }
    }
}

#[component]
fn ShowSentNote(email: String, on_new: EventHandler<()>) -> Element {
    rsx! {
        section { class: "mt-8 flex flex-col gap-1 rounded-lg bg-muted p-5", role: "status", tabindex: "-1",
            onmounted: move |event| async move {
                let _ = event.scroll_to(ScrollBehavior::Smooth).await;
                let _ = event.set_focus(true).await;
            },
            h2 { class: "text-xl font-bold text-foreground", "We have your message" }
            p { class: "break-words text-base leading-6 text-foreground/80", "The answer comes to {email}" }
            button { r#type: "button", class: "mt-2 min-h-11 cursor-pointer self-start text-base font-semibold text-foreground underline underline-offset-4", onclick: move |_| on_new.call(()), "Write one more" }
        }
    }
}
