use dioxus::prelude::*;

use crate::ui::long_press::ShowLongPress;

use crate::api::client::ApiError;
use crate::api::credit_calls::load_credits;
use crate::api::credit_calls::load_late_bill;
use crate::api::credit_calls::restore_plan;
use crate::api::credit_calls::stop_plan;
use crate::api::credit_types::BillingStatus;
use crate::api::credit_types::EndReason;
use crate::api::credit_types::LateBill;
use crate::api::credit_types::PaidPlan;
use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanView;
use crate::api::session::use_api;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::load_state::ShowErrorText;
use crate::views::plan::cancel_words::is_late;
use crate::views::plan::cancel_words::ShowCancelWords;
use crate::views::plan::end_question::ShowEndQuestion;
use crate::views::plan::end_question::ShowSmallerPlan;
use crate::views::plan::plan_words::find_shown_plan;
use crate::views::plan::plan_words::format_plan_name;
use crate::views::plan::BUTTON;
use crate::views::plan::OUTLINE;

const ROW: &str = "flex min-h-16 w-full cursor-pointer items-center text-left text-base \
    font-semibold text-foreground hover:underline disabled:opacity-60";

#[component]
pub fn ShowPlanEnd(paid: PaidPlan, on_change: EventHandler<()>) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let name = format_plan_name(paid.plan);
    if !paid.is_ending {
        return rsx! {
            Link { to: Route::CancelPlan {}, class: ROW, "Cancel the plan" }
        };
    }
    let start = move |_| {
        attempt.start(async move {
            restore_plan().await?;
            toasts.show(IconName::Check, format!("{name} goes on"));
            on_change.call(());
            Ok(())
        });
    };
    rsx! {
        button { r#type: "button", class: ROW, disabled: attempt.is_running(), onclick: start, "Go on with {name}" }
        ShowProblemBox { attempt }
    }
}

async fn load_cancel() -> Result<(PlanView, Option<LateBill>), ApiError> {
    let plan = load_credits().await?;
    let bill = if is_late(&plan) {
        load_late_bill().await?
    } else {
        None
    };
    Ok((plan, bill))
}

#[component]
pub fn ShowCancel() -> Element {
    let mut answer = use_api(load_cancel);
    let on_old_page = use_callback(move |()| answer.restart());
    let found = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to: Route::Credits {}, label: "Back" }
            match found {
                None => rsx! {
                    div { class: "skeleton h-20 rounded-lg" }
                    div { class: "skeleton h-48 rounded-lg" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok((plan, bill))) => rsx! { ShowCancelPage { plan, bill, on_old_page } },
            }
        }
    }
}

#[component]
fn ShowCancelPage(
    plan: PlanView,
    bill: Option<LateBill>,
    on_old_page: EventHandler<()>,
) -> Element {
    let reason = use_signal(|| None);
    let mut smaller = use_signal(|| None);
    let paid = plan.subscription.clone().filter(|paid| !paid.is_ending);
    let Some(paid) = paid else {
        return rsx! {
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "You have no plan to cancel" }
        };
    };
    if let Some(wanted) = smaller() {
        return rsx! { ShowSmallerPlan { wanted, on_return: move |()| smaller.set(None) } };
    }
    let is_closed = is_late(&plan) || plan.is_over;
    let current = plan.plan;
    rsx! {
        ShowCancelWords { plan, bill, paid: paid.clone() }
        ShowEndQuestion { is_closed, reason, on_smaller: move |wanted| smaller.set(Some(wanted)) }
        ShowCancelActions { paid, current, reason: reason(), on_old_page }
    }
}

#[component]
fn ShowCancelActions(
    paid: PaidPlan,
    current: PlanKind,
    reason: Option<EndReason>,
    on_old_page: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let pages = navigator();
    let name = format_plan_name(find_shown_plan(current, &paid));
    let toast = if paid.status == BillingStatus::PastDue {
        format!("{name} ended. You do not pay the open bill")
    } else {
        format!("{name} ends")
    };
    let start = move |()| {
        let toast = toast.clone();
        attempt.start(async move {
            if let Err(error) = stop_plan(reason).await {
                if error.is_conflict() {
                    on_old_page.call(());
                }
                return Err(error.into());
            }
            toasts.show(IconName::Check, toast);
            pages.replace(Route::Credits {});
            Ok(())
        });
    };
    rsx! {
        ShowProblemBox { attempt }
        div { class: "flex flex-col gap-3 border-t border-border pt-4",
            ShowLongPress { label: "Cancel the plan", class: "{BUTTON} rounded-md px-3", disabled: attempt.is_running(), on_done: start }
            Link { to: Route::Credits {}, class: OUTLINE, "Keep {name}" }
        }
    }
}
