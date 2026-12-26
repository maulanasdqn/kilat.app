use dioxus::prelude::*;

use crate::api::account_types::PlanEnd;
use crate::api::post_types::Allowance;
use crate::api::post_types::WriteStop;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::account::confirm_sheet::ShowSendAgain;
use crate::views::create::post_words::format_write_stop;
use crate::views::load_state::ASK_OWNER;

const BUTTON: &str = "flex min-h-13 w-full items-center justify-center rounded-lg bg-primary px-4 \
    text-base font-semibold text-primary-foreground hover:bg-primary/85";

pub fn has_stop(allowance: Option<&Allowance>) -> bool {
    let credits = allowance.and_then(|allowance| allowance.credits.as_ref());
    credits.is_some_and(|credits| credits.stop.is_some())
}

pub fn is_plan_over(end: Option<PlanEnd>, allowance: Option<&Allowance>) -> bool {
    let credits = allowance.and_then(|allowance| allowance.credits.as_ref());
    let stop = credits.and_then(|credits| credits.stop);
    match allowance {
        Some(_) => matches!(stop, Some(WriteStop::TrialOver | WriteStop::PlanOver)),
        None => end.is_some(),
    }
}

#[component]
pub fn ShowWriteStop(allowance: Option<Allowance>) -> Element {
    let is_owner = use_session().can_choose_plan();
    let Some(credits) = allowance.and_then(|allowance| allowance.credits) else {
        return rsx! {};
    };
    let Some(title) = format_write_stop(&credits) else {
        return rsx! {};
    };
    if !is_owner && credits.stop == Some(WriteStop::Credits) {
        return rsx! {};
    }
    rsx! {
        div { role: "status", class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            if credits.stop == Some(WriteStop::Email) {
                ShowEmailStop { title }
            } else {
                div { class: "flex flex-col gap-1",
                    p { class: "text-lg font-bold leading-7 text-foreground", "{title}" }
                    p { class: "text-base leading-6 text-foreground/80", "Your posts stay here. You can read and copy them" }
                }
                if credits.can_pay {
                    Link { to: Route::EmptyCredits { posts: 0, post: String::new() }, class: BUTTON, "See the plans" }
                } else if !is_owner {
                    p { class: "text-base font-semibold leading-6 text-foreground", "{ASK_OWNER}" }
                }
            }
        }
    }
}

#[component]
fn ShowEmailStop(title: String) -> Element {
    let person = use_session().person();
    let email = person.map(|person| person.email).unwrap_or_default();
    let mut note = use_signal(String::new);
    rsx! {
        div { class: "flex flex-col gap-1",
            p { class: "text-lg font-bold leading-7 text-foreground", "{title}" }
            p { class: "break-words text-base leading-6 text-foreground/80", "Open the link that we sent to {email}" }
        }
        ShowSendAgain { label: "Send the email again", on_done: move |text| note.set(text) }
        p { class: "text-base font-semibold text-foreground empty:hidden", "{note}" }
    }
}
