use dioxus::prelude::*;

use crate::api::credit_calls::load_credits;
use crate::api::credit_calls::load_own_work;
use crate::api::credit_calls::save_plan_end;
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
use crate::views::plan::plan_words::find_shown_plan;
use crate::views::plan::plan_words::format_plan_name;
use crate::views::plan::work_words::format_cancel_title;
use crate::views::plan::work_words::list_cancel_rows;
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

#[component]
pub fn ShowCancel() -> Element {
    let answer = use_api(load_credits);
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
                Some(Ok(plan)) => rsx! { ShowCancelPage { plan } },
            }
        }
    }
}

#[component]
fn ShowCancelPage(plan: PlanView) -> Element {
    let answer = use_api(load_own_work);
    let answer = answer.read();
    let work = answer.as_ref().and_then(|found| found.as_ref().ok());
    let paid = plan.subscription.clone().filter(|paid| !paid.is_ending);
    let Some(paid) = paid else {
        return rsx! {
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "You have no plan to cancel" }
        };
    };
    let [title, line] = format_cancel_title(&paid, plan.plan);
    let day = format_date(&paid.next_bill_at).unwrap_or_default();
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "{title}" }
            p { class: "text-base leading-6 text-foreground/80", "{line}" }
        }
        if work.is_some() {
            section { class: "flex flex-col",
            h2 { class: "text-xl font-bold text-foreground", "After {day}" }
            ul { class: "divide-y divide-border",
                for [name, detail] in work.into_iter().flat_map(|work| list_cancel_rows(&plan, &paid, work)) {
                    li { key: "{name}", class: "flex flex-col gap-1 py-5",
                        p { class: "text-lg font-semibold leading-6 text-foreground", "{name}" }
                        p { class: "text-[0.9375rem] leading-[1.375rem] text-foreground/80", "{detail}" }
                    }
                }
            }
            }
        }
        ShowCancelActions { paid, current: plan.plan }
    }
}

#[component]
fn ShowCancelActions(paid: PaidPlan, current: PlanKind) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let pages = navigator();
    let name = format_plan_name(find_shown_plan(current, &paid));
    let start = move |_| {
        attempt.start(async move {
            save_plan_end(true).await?;
            toasts.show(IconName::Check, format!("{name} ends"));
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
