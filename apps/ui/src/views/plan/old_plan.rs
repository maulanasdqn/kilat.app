use dioxus::prelude::*;

use crate::api::credit_calls::load_plan_move;
use crate::api::credit_calls::start_plan_move;
use crate::api::credit_types::PlanKind;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::plan::plan_words::format_plan_name;
use crate::views::plan::BUTTON;

#[component]
pub fn ShowOldPlanButton(plan: PlanKind, on_change: EventHandler<()>) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let name = format_plan_name(plan);
    let start = move |_| {
        attempt.start(async move {
            let wanted = load_plan_move(plan, false).await?;
            start_plan_move(&wanted).await?;
            toasts.show(IconName::Check, format!("{name} goes on"));
            on_change.call(());
            Ok(())
        });
    };
    rsx! {
        ShowProblemBox { attempt }
        button { r#type: "button", class: BUTTON, disabled: attempt.is_running(), onclick: start, "Keep {name}" }
    }
}
