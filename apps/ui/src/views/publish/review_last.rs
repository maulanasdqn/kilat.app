use dioxus::prelude::*;

use crate::api::plan_calls::delete_plan;
use crate::api::plan_calls::load_review;
use crate::api::plan_types::PostReview;
use crate::api::session::use_session;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::publish::review_turn::LastStep;

const CHANGE_NOTE: &str =
    "kilat changes the post before this one. You see it again after the others";

#[component]
pub fn ShowLastStep(last: Option<LastStep>, on_undo: EventHandler<PostReview>) -> Element {
    let attempt = use_attempt();
    let undo = use_callback(move |id: String| {
        attempt.start(async move {
            delete_plan(&id).await?;
            on_undo.call(load_review().await?);
            Ok(())
        });
    });
    let start = if use_session().must_get_yes() {
        "Waits for a yes"
    } else {
        "Planned"
    };
    rsx! {
        match last {
            None => rsx! {},
            Some(LastStep::Changed) => rsx! {
                p { role: "status", class: "text-[0.9375rem] leading-6 text-muted-foreground", "{CHANGE_NOTE}" }
            },
            Some(LastStep::Planned { id, line }) => rsx! {
                div { class: "-my-2 flex items-center justify-between gap-4",
                    p { role: "status", class: "min-w-0 text-[0.9375rem] leading-6 text-muted-foreground", "{start}: {line}" }
                    button { r#type: "button", class: "-mr-3 min-h-11 shrink-0 cursor-pointer px-3 text-base font-semibold text-foreground hover:underline disabled:opacity-60", disabled: attempt.is_running(), onclick: move |_| undo.call(id.clone()), "Undo" }
                }
                ShowProblemBox { attempt }
            },
        }
    }
}
