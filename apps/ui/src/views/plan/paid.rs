use dioxus::prelude::*;

use crate::api::credit_calls::load_credits;
use crate::api::credit_calls::load_new_plan;
use crate::api::credit_types::PaidPlan;
use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanView;
use crate::api::word_store::delete_words;
use crate::api::word_store::load_words;
use crate::browser::wait_for_millis;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::plan::bills::BRAND_PLAN;
use crate::views::plan::plan_words::format_plan_name;
use crate::views::plan::BUTTON;

const POLL_MILLIS: u32 = 1_500;
const MAX_POLLS: usize = 20;
const ASK_TURNS: usize = 4;

fn find_ready_plan(plan: PlanView) -> Option<PaidPlan> {
    let has_credits = plan.plan != PlanKind::Trial;
    let paid = plan.subscription;
    paid.filter(|paid| paid.is_in_trial || has_credits)
}

async fn take_next_page() -> Route {
    let for_brand = load_words::<bool>(BRAND_PLAN).await.unwrap_or(false);
    delete_words(BRAND_PLAN);
    if for_brand {
        return Route::NewBrand {};
    }
    Route::Credits {}
}

#[component]
pub fn ShowPaid() -> Element {
    let mut is_late = use_signal(|| false);
    let toasts = use_toasts();
    let pages = navigator();
    use_future(move || async move {
        for turn in 0..MAX_POLLS {
            if turn % ASK_TURNS == 0 {
                load_new_plan().await.ok();
            }
            let plan = load_credits().await.ok();
            if let Some(paid) = plan.and_then(find_ready_plan) {
                let name = format_plan_name(paid.plan);
                toasts.show(IconName::Check, format!("{name} is your plan now"));
                pages.replace(take_next_page().await);
                return;
            }
            wait_for_millis(POLL_MILLIS).await;
        }
        is_late.set(true);
    });
    let line = if is_late() {
        "We did not get your payment yet. If you paid, your plan starts by itself, and you do not pay two times"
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
