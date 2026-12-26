use dioxus::prelude::*;

use crate::api::credit_calls::load_credits;
use crate::api::credit_types::BillingStatus;
use crate::api::credit_types::PlanView;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::load_state::ShowErrorText;
use crate::views::plan::old_plan::ShowOldPlanButton;
use crate::views::plan::plan_rows::ShowPlanRows;
use crate::views::plan::plan_words::count_left_percent;
use crate::views::plan::plan_words::format_credit_title;
use crate::views::plan::plan_words::format_new_credits;
use crate::views::plan::plan_words::format_plan_end;
use crate::views::plan::plan_words::format_plan_title;
use crate::views::plan::plan_words::format_used_before;
use crate::views::plan::plan_words::format_work_line;
use crate::views::plan::plan_words::is_next_smaller;
use crate::views::plan::BUTTON;

const OWNER_PAYS: &str = "The owner of this workspace sees the payment";
const CHANGE: &str = "flex min-h-11 shrink-0 items-center rounded-lg border border-foreground/40 \
    px-4 text-base font-semibold text-foreground hover:bg-muted";

#[component]
pub fn ShowCredits() -> Element {
    let mut version = use_signal(|| 0);
    let answer = use_api(move || {
        version();
        load_credits()
    });
    let found = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-7",
            ShowBackLink { to: Route::Settings {}, label: "Back" }
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "Plan and credits" }
            match found {
                None => rsx! {
                    div { class: "skeleton h-14 rounded-lg" }
                    div { class: "skeleton h-40 rounded-lg" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(plan)) => rsx! { ShowPlan { plan, on_change: move |()| version += 1 } },
            }
        }
    }
}

#[component]
fn ShowPlan(plan: PlanView, on_change: EventHandler<()>) -> Element {
    let title = format_plan_title(&plan);
    let is_owner = use_session().can_choose_plan();
    let end = if is_owner {
        format_plan_end(&plan)
    } else {
        OWNER_PAYS.to_string()
    };
    let paid = plan.subscription.clone();
    let current = plan.plan;
    let has_smaller_next = is_next_smaller(&plan);
    let is_late = paid
        .as_ref()
        .is_some_and(|paid| paid.status == BillingStatus::PastDue);
    rsx! {
        div { class: "flex flex-col gap-4",
            ShowPlanHead { title, end, can_change: paid.is_some() && !has_smaller_next }
            if has_smaller_next {
                ShowOldPlanButton { plan: current, on_change }
            }
            if paid.is_none() && plan.can_pay {
                Link { to: Route::Plans {}, class: BUTTON, "Choose a plan" }
            }
        }
        if is_late {
            div { role: "alert", class: "rounded-lg bg-destructive/20 p-4 text-foreground",
                p { class: "font-semibold", "Your last payment did not work" }
                Link { to: Route::LateBillPage {}, class: "inline-flex min-h-11 items-center font-semibold hover:underline", "See what to do" }
            }
        }
        ShowCreditCard { plan }
        if let Some(paid) = paid {
            ShowPlanRows { paid, on_change }
        }
    }
}

#[component]
fn ShowPlanHead(title: String, end: String, can_change: bool) -> Element {
    rsx! {
        div { class: "flex items-center justify-between gap-4",
            div { class: "flex min-w-0 flex-col gap-1",
                h2 { class: "text-xl font-bold text-foreground", "{title}" }
                p { class: "text-base leading-6 text-foreground/80", "{end}" }
            }
            if can_change {
                Link { to: Route::Plans {}, class: CHANGE, "Change" }
            }
        }
    }
}

#[component]
fn ShowCreditCard(plan: PlanView) -> Element {
    let percent = count_left_percent(&plan);
    let title = format_credit_title(&plan);
    let next = format_new_credits(&plan);
    let used_before = format_used_before(&plan);
    rsx! {
        div { class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-xl font-bold text-foreground", "{title}" }
                if let Some(next) = next {
                    p { class: "text-[0.9375rem] leading-[1.375rem] text-foreground/80", "{next}" }
                }
            }
            if !plan.is_over {
                div { class: "h-2 w-full overflow-hidden rounded-full bg-foreground/15", aria_hidden: true,
                    div { class: "h-full rounded-full bg-foreground", style: "width: {percent}%" }
                }
            }
            if let Some(line) = used_before.clone() {
                p { class: "text-base leading-6 text-foreground/80", "{line}" }
            }
            if plan.work.is_empty() && used_before.is_none() {
                p { class: "text-base leading-6 text-foreground/80", "You used no credits yet. To look at ads and save them costs none" }
            }
            ul { class: "flex flex-col gap-2",
                for [work, credits] in plan.work.iter().map(format_work_line) {
                    li { key: "{work}", class: "flex items-center justify-between text-base leading-6",
                        span { class: "text-foreground", "{work}" }
                        span { class: "text-foreground/80", "{credits}" }
                    }
                }
            }
        }
    }
}
