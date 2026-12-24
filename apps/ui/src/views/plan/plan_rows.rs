use dioxus::prelude::*;

use crate::api::credit_calls::load_billing_page;
use crate::api::credit_calls::load_invoices;
use crate::api::credit_types::BillingPage;
use crate::api::credit_types::PaidPlan;
use crate::api::credit_types::PlanKind;
use crate::api::session::use_api;
use crate::browser::open_address;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::format::format_noun_count;
use crate::views::plan::cancel::ShowPlanEnd;
use crate::views::plan::plan_words::format_invoice_line;

const ROW: &str =
    "flex min-h-16 w-full cursor-pointer items-center justify-between gap-4 border-b \
    border-border py-3 text-left text-base leading-6 text-foreground hover:underline \
    disabled:cursor-default disabled:no-underline";

#[component]
pub fn ShowPlanRows(paid: PaidPlan, current: PlanKind, on_change: EventHandler<()>) -> Element {
    let card = match &paid.card_end {
        Some(end) => format!("Card that ends in {end}"),
        None => "Card".to_string(),
    };
    rsx! {
        div { class: "flex flex-col",
            ShowPageRow { page: BillingPage::Card, label: card, action: "Change" }
            ShowInvoices {}
            ShowPageRow { page: BillingPage::Company, label: "Company and VAT number", action: "Add or change" }
            ShowPlanEnd { paid, current, on_change }
        }
    }
}

#[component]
pub fn ShowPageRow(page: BillingPage, label: String, action: &'static str) -> Element {
    let attempt = use_attempt();
    let start = move |_| {
        attempt.start(async move {
            open_address(&load_billing_page(page).await?);
            Ok(())
        });
    };
    rsx! {
        button { r#type: "button", class: ROW, disabled: attempt.is_running(), onclick: start,
            span { class: "font-semibold", "{label}" }
            span { class: "text-foreground/80", "{action}" }
        }
        ShowProblemBox { attempt }
    }
}

#[component]
fn ShowInvoices() -> Element {
    let answer = use_api(load_invoices);
    let mut is_open = use_signal(|| false);
    let found = answer.read().clone();
    let count = match &found {
        Some(Ok(invoices)) => format_noun_count(invoices.len() as i64, "invoice"),
        Some(Err(_)) => "kilat could not read them".to_string(),
        None => String::new(),
    };
    let invoices = found.and_then(Result::ok).unwrap_or_default();
    let is_empty = invoices.is_empty();
    rsx! {
        button { r#type: "button", class: ROW, disabled: is_empty, aria_expanded: is_open(), onclick: move |_| is_open.toggle(),
            span { class: "font-semibold", "Invoices" }
            span { class: "text-foreground/80", "{count}" }
        }
        if is_open() {
            ul { class: "flex flex-col gap-3 border-b border-border py-4",
                for invoice in invoices {
                    li { key: "{invoice.created_at}", class: "flex items-center justify-between gap-4 text-base leading-6",
                        span { class: "text-foreground", "{format_invoice_line(&invoice)}" }
                        if let Some(url) = invoice.url.clone() {
                            a { href: url, target: "_blank", rel: "noopener noreferrer", class: "py-2.5 font-semibold text-foreground hover:underline", "Open" }
                        }
                    }
                }
            }
        }
    }
}
