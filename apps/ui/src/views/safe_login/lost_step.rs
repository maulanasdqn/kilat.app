use dioxus::prelude::*;

use crate::api::safe_login::hide_lost_step;
use crate::api::safe_login::load_second_step;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;

const BUTTON: &str = "motion-press flex min-h-12 w-full cursor-pointer items-center \
    justify-center rounded-lg px-5 text-base font-semibold text-foreground mouse:w-auto";

#[component]
pub fn ShowLostStep() -> Element {
    let person = use_session().person();
    let is_moved = person.is_some_and(|person| person.features.move_visit.is_some());
    if !is_moved {
        return rsx! {};
    }
    rsx! { ShowLostCard {} }
}

#[component]
fn ShowLostCard() -> Element {
    let answer = use_api(load_second_step);
    let attempt = use_attempt();
    let mut is_hidden = use_signal(|| false);
    let is_lost = matches!(&*answer.read(), Some(Ok(step)) if step.is_open && step.is_lost);
    if !is_lost || is_hidden() {
        return rsx! {};
    }
    let hide = move |_| {
        attempt.start(async move {
            hide_lost_step().await?;
            is_hidden.set(true);
            Ok(())
        });
    };
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-lg font-semibold text-foreground", "Your second step did not move with you" }
                p { class: "text-base leading-6 text-foreground/85", "Now your password alone opens your account" }
            }
            ShowProblemBox { attempt }
            div { class: "flex flex-col gap-1 mouse:flex-row mouse:gap-3",
                Link { to: Route::SecondStepPage {}, class: "{BUTTON} border border-foreground/30 hover:bg-background", "Turn it on again" }
                button { r#type: "button", class: "{BUTTON} hover:underline", disabled: attempt.is_running(), onclick: hide, "Not now" }
            }
        }
    }
}
