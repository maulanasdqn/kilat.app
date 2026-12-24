use dioxus::prelude::*;

use crate::api::credit_calls::load_billing_page;
use crate::api::credit_calls::load_late_bill;
use crate::api::credit_calls::pay_late_bill;
use crate::api::credit_calls::save_new_card;
use crate::api::credit_types::BillingPage;
use crate::api::credit_types::LateBill;
use crate::api::session::use_api;
use crate::browser::open_address;
use crate::layout::ShowBackLink;
use crate::local_time::is_time_over;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::load_state::ShowErrorText;
use crate::views::plan::late_words::format_late_line;
use crate::views::plan::late_words::format_late_title;
use crate::views::plan::late_words::list_late_rows;
use crate::views::plan::plan_words::format_plan_name;
use crate::views::plan::BUTTON;
use crate::views::plan::OUTLINE;

#[component]
pub fn ShowLateBill() -> Element {
    let answer = use_api(load_late_bill);
    let found = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to: Route::Credits {}, label: "Back" }
            match found {
                None => rsx! {
                    div { class: "skeleton h-24 rounded-lg" }
                    div { class: "skeleton h-56 rounded-lg" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(None)) => rsx! {
                    h1 { class: "text-3xl font-bold tracking-tight text-foreground", "You have no open bill" }
                    Link { to: Route::Credits {}, class: BUTTON, "See Plan and credits" }
                },
                Some(Ok(Some(bill))) => rsx! { ShowBill { bill } },
            }
        }
    }
}

#[component]
fn ShowBill(bill: LateBill) -> Element {
    let is_stopped = is_time_over(&bill.stops_at);
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "{format_late_title(&bill)}" }
            p { class: "text-base leading-6 text-foreground/80", "{format_late_line(&bill)}" }
        }
        ul { class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            for [name, detail] in list_late_rows(&bill, is_stopped) {
                li { key: "{name}", class: "flex flex-col gap-1",
                    p { class: "text-lg font-semibold leading-6 text-foreground", "{name}" }
                    p { class: "text-[0.9375rem] leading-[1.375rem] text-foreground/80", "{detail}" }
                }
            }
        }
        ShowBillActions { bill }
    }
}

#[component]
fn ShowBillActions(bill: LateBill) -> Element {
    let attempt = use_attempt();
    let mut has_tried = use_signal(|| false);
    let toasts = use_toasts();
    let pages = navigator();
    let name = format_plan_name(bill.plan);
    let open_card = move |_| {
        attempt.start(async move {
            open_address(&load_billing_page(BillingPage::Card).await?);
            Ok(())
        });
    };
    let try_again = move |_| {
        attempt.start(async move {
            has_tried.set(true);
            pay_late_bill().await?;
            toasts.show(IconName::Check, format!("You paid. {name} goes on"));
            pages.replace(Route::Credits {});
            Ok(())
        });
    };
    let is_running = attempt.is_running();
    let url = bill.url.filter(|_| has_tried() && !is_running);
    rsx! {
        ShowProblemBox { attempt }
        div { class: "flex flex-col gap-3 border-t border-border pt-4",
            button { r#type: "button", class: BUTTON, disabled: is_running, onclick: open_card, "Use a different card" }
            button { r#type: "button", class: OUTLINE, disabled: is_running, onclick: try_again, "Try this card again" }
            if let Some(url) = url {
                a { href: url, class: "flex min-h-11 items-center justify-center text-center text-base font-semibold text-foreground hover:underline", "Your bank wants you to confirm it? Pay here" }
            }
        }
    }
}

#[component]
pub fn ShowNewCard() -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let pages = navigator();
    use_effect(move || {
        attempt.start(async move {
            save_new_card().await?;
            toasts.show(IconName::Check, "Your new card is saved".to_string());
            pages.replace(Route::Credits {});
            Ok(())
        });
    });
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "kilat saves your new card" }
            ShowProblemBox { attempt }
            if attempt.is_running() {
                div { class: "skeleton h-40 rounded-lg" }
            } else {
                Link { to: Route::LateBillPage {}, class: BUTTON, "Use a different card" }
                Link { to: Route::Credits {}, class: OUTLINE, "Back to Plan and credits" }
            }
        }
    }
}
