use dioxus::prelude::*;

use crate::api::credit_calls::save_plan_end;
use crate::api::credit_types::PaidPlan;
use crate::api::credit_types::PlanKind;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::plan::plan_words::format_cancel_line;
use crate::views::plan::plan_words::format_plan_name;

const ROW: &str = "min-h-16 w-full cursor-pointer text-left text-base font-semibold \
    text-foreground hover:underline disabled:opacity-60";
const HALF: &str = "min-h-13 flex-1 cursor-pointer rounded-lg border border-foreground/40 px-3 \
    text-base font-semibold text-foreground hover:bg-background disabled:opacity-60";

#[component]
pub fn ShowPlanEnd(paid: PaidPlan, current: PlanKind, on_change: EventHandler<()>) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let mut is_sure = use_signal(|| false);
    let name = format_plan_name(paid.plan);
    let save_end = move |is_ending: bool| {
        attempt.start(async move {
            save_plan_end(is_ending).await?;
            is_sure.set(false);
            let word = if is_ending { "ends" } else { "goes on" };
            toasts.show(IconName::Check, format!("{name} {word}"));
            on_change.call(());
            Ok(())
        });
    };
    if paid.is_ending {
        return rsx! {
            button { r#type: "button", class: ROW, disabled: attempt.is_running(), onclick: move |_| save_end(false), "Go on with {name}" }
            ShowProblemBox { attempt }
        };
    }
    if !is_sure() {
        return rsx! {
            button { r#type: "button", class: ROW, onclick: move |_| is_sure.set(true), "Cancel the plan" }
        };
    }
    rsx! {
        div { class: "mt-4 flex flex-col gap-3 rounded-lg bg-muted p-5",
            p { role: "alert", class: "text-base leading-6 text-foreground", "{format_cancel_line(&paid, current)}" }
            ShowProblemBox { attempt }
            div { class: "flex gap-3",
                button { r#type: "button", class: HALF, disabled: attempt.is_running(), onclick: move |_| save_end(true), "Cancel the plan" }
                button { r#type: "button", class: HALF, onclick: move |_| is_sure.set(false), "Do not cancel" }
            }
        }
    }
}
