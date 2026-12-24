use dioxus::prelude::*;

use crate::api::credit_calls::load_credits;
use crate::api::credit_types::PaidPlan;
use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanView;
use crate::browser::wait_for_millis;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::plan::plan_words::format_plan_name;
use crate::views::plan::BUTTON;

const POLL_MILLIS: u32 = 1_500;
const MAX_POLLS: usize = 20;

fn find_ready_plan(plan: PlanView) -> Option<PaidPlan> {
    let has_credits = plan.plan != PlanKind::Trial;
    let paid = plan.subscription;
    paid.filter(|paid| paid.is_in_trial || has_credits)
}

#[component]
pub fn ShowPaid() -> Element {
    let mut is_late = use_signal(|| false);
    let toasts = use_toasts();
    let pages = navigator();
    use_future(move || async move {
        for _ in 0..MAX_POLLS {
            let plan = load_credits().await.ok();
            if let Some(paid) = plan.and_then(find_ready_plan) {
                let name = format_plan_name(paid.plan);
                toasts.show(IconName::Check, format!("{name} is your plan now"));
                pages.replace(Route::Credits {});
                return;
            }
            wait_for_millis(POLL_MILLIS).await;
        }
        is_late.set(true);
    });
    let line = if is_late() {
        "The payment page did not answer yet. Your plan starts when it does, and you do not pay two times"
    } else {
        "This takes a few seconds"
    };
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            div { role: "status", class: "flex flex-col gap-2",
                h1 { class: "text-3xl font-bold tracking-tight text-foreground", "kilat gets your plan ready" }
                p { class: "text-base leading-6 text-muted-foreground", "{line}" }
            }
            if is_late() {
                Link { to: Route::Create {}, class: BUTTON, "Back to my posts" }
            } else {
                div { class: "skeleton h-40 rounded-lg" }
            }
        }
    }
}
