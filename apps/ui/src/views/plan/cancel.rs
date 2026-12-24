use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::credit_calls::load_credits;
use crate::api::credit_calls::load_late_bill;
use crate::api::credit_calls::load_own_work;
use crate::api::credit_calls::save_plan_end;
use crate::api::credit_types::BillingStatus;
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
use crate::views::dates::format_date;
use crate::views::load_state::ShowErrorText;
use crate::views::plan::late_words::format_late_cancel;
use crate::views::plan::late_words::list_late_cancel;
use crate::views::plan::plan_words::find_shown_plan;
use crate::views::plan::plan_words::format_plan_name;
use crate::views::plan::work_words::format_cancel_title;
use crate::views::plan::work_words::list_cancel_rows;
use crate::views::plan::work_words::WordPair;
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
            save_plan_end(false).await?;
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

fn is_late(plan: &PlanView) -> bool {
    let paid = plan.subscription.as_ref();
    paid.is_some_and(|paid| paid.status == BillingStatus::PastDue)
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
    let answer = use_api(load_own_work);
    let answer = answer.read();
    let work = answer.as_ref().and_then(|found| found.as_ref().ok());
    let paid = plan.subscription.clone().filter(|paid| !paid.is_ending);
    let Some(paid) = paid else {
        return rsx! {
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "You have no plan to cancel" }
        };
    };
    let is_late = is_late(&plan);
    let [title, line] = if is_late {
        format_late_cancel(&plan, &paid, bill.as_ref())
    } else {
        format_cancel_title(&paid, plan.plan)
    };
    let heading = if is_late {
        "After you cancel".to_string()
    } else {
        format!(
            "After {}",
            format_date(&paid.next_bill_at).unwrap_or_default()
        )
    };
    let rows = work.map(|work| {
        if is_late {
            list_late_cancel(&plan, work)
        } else {
            list_cancel_rows(&plan, &paid, work)
        }
    });
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "{title}" }
            p { class: "text-base leading-6 text-foreground/80", "{line}" }
        }
        if let Some(rows) = rows.filter(|rows| !rows.is_empty()) {
            ShowCancelRows { heading, rows }
        }
        ShowCancelActions { paid, current: plan.plan, on_old_page }
    }
}

#[component]
fn ShowCancelRows(heading: String, rows: Vec<WordPair>) -> Element {
    rsx! {
        section { class: "flex flex-col",
            h2 { class: "text-xl font-bold text-foreground", "{heading}" }
            ul { class: "divide-y divide-border",
                for [name, detail] in rows {
                    li { key: "{name}", class: "flex flex-col gap-1 py-5",
                        p { class: "text-lg font-semibold leading-6 text-foreground", "{name}" }
                        p { class: "text-[0.9375rem] leading-[1.375rem] text-foreground/80", "{detail}" }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowCancelActions(paid: PaidPlan, current: PlanKind, on_old_page: EventHandler<()>) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let pages = navigator();
    let name = format_plan_name(find_shown_plan(current, &paid));
    let toast = if paid.status == BillingStatus::PastDue {
        format!("{name} ended. You do not pay the open bill")
    } else {
        format!("{name} ends")
    };
    let start = move |_| {
        let toast = toast.clone();
        attempt.start(async move {
            if let Err(error) = save_plan_end(true).await {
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
            button { r#type: "button", class: BUTTON, disabled: attempt.is_running(), onclick: start, "Cancel the plan" }
            Link { to: Route::Credits {}, class: OUTLINE, "Keep {name}" }
        }
    }
}
