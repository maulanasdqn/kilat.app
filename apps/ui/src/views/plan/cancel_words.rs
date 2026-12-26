use dioxus::prelude::*;

use crate::api::credit_calls::load_own_work;
use crate::api::credit_types::BillingStatus;
use crate::api::credit_types::LateBill;
use crate::api::credit_types::PaidPlan;
use crate::api::credit_types::PlanView;
use crate::api::session::use_api;
use crate::views::dates::format_date;
use crate::views::plan::late_words::format_late_cancel;
use crate::views::plan::late_words::list_late_cancel;
use crate::views::plan::work_words::format_cancel_title;
use crate::views::plan::work_words::list_cancel_rows;
use crate::views::plan::work_words::WordPair;

pub fn is_late(plan: &PlanView) -> bool {
    let paid = plan.subscription.as_ref();
    paid.is_some_and(|paid| paid.status == BillingStatus::PastDue)
}

#[component]
pub fn ShowCancelWords(plan: PlanView, bill: Option<LateBill>, paid: PaidPlan) -> Element {
    let answer = use_api(load_own_work);
    let answer = answer.read();
    let work = answer.as_ref().and_then(|found| found.as_ref().ok());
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
