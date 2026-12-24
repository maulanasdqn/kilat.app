use dioxus::prelude::*;

use crate::api::credit_calls::load_plan_move;
use crate::api::credit_calls::start_checkout;
use crate::api::credit_calls::start_plan_move;
use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanMove;
use crate::api::credit_types::PlanOffers;
use crate::browser::open_address;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::load_state::ShowErrorText;
use crate::views::plan::offer_words::build_first_bill;
use crate::views::plan::offer_words::build_move_bill;
use crate::views::plan::offer_words::Bill;
use crate::views::plan::BUTTON;

const ACTIONS: &str = "sticky bottom-0 z-20 -mx-4 flex flex-col gap-3 border-t border-border \
    bg-background px-4 pb-3 pt-4 sm:mx-0 sm:px-0 \
    lg:static lg:self-start lg:border-0 lg:p-0";

#[component]
pub fn ShowFirstBill(
    offers: PlanOffers,
    plan: PlanKind,
    #[props(default)] is_today: bool,
) -> Element {
    let attempt = use_attempt();
    let offer = offers.offers.iter().find(|offer| offer.plan == plan);
    let Some(bill) = offer.map(|offer| build_first_bill(&offers, (offer, is_today))) else {
        return rsx! {};
    };
    let start = move |()| {
        attempt.start(async move {
            open_address(&start_checkout(plan, is_today).await?);
            Ok(())
        });
    };
    rsx! {
        ShowBill { bill, attempt, on_start: start }
    }
}

#[component]
pub fn ShowMoveBill(
    offers: PlanOffers,
    plan: ReadSignal<PlanKind>,
    #[props(default)] is_today: bool,
) -> Element {
    let attempt = use_attempt();
    let pages = navigator();
    let mut found = use_resource(move || load_plan_move(plan(), is_today));
    let answer = found.read().clone();
    let start = move |wanted: PlanMove| {
        attempt.start(async move {
            if let Err(error) = start_plan_move(&wanted).await {
                found.restart();
                return Err(error.into());
            }
            pages.replace(Route::Credits {});
            Ok(())
        });
    };
    match answer {
        Some(Ok(wanted)) if wanted.plan == plan() => rsx! {
            ShowBill { bill: build_move_bill(&offers, &wanted), attempt, on_start: move |()| start(wanted.clone()) }
        },
        Some(Err(error)) => rsx! { ShowErrorText { error } },
        _ => rsx! { div { class: "skeleton h-36 rounded-lg" } },
    }
}

#[component]
fn ShowBill(bill: Bill, attempt: Attempt, on_start: EventHandler<()>) -> Element {
    rsx! {
        div { class: ACTIONS,
            dl { class: "flex flex-col gap-2 text-base leading-6 lg:gap-3",
                for [label, amount] in bill.rows {
                    div { key: "{label}", class: "flex justify-between gap-4",
                        dt { class: "text-foreground/80", "{label}" }
                        dd { class: "font-semibold text-foreground", "{amount}" }
                    }
                }
            }
            ShowProblemBox { attempt }
            button { r#type: "button", class: BUTTON, disabled: attempt.is_running(), onclick: move |_| on_start.call(()), "{bill.button}" }
            p { class: "text-center text-[0.9375rem] leading-6 text-muted-foreground", "Cancel at any time in Plan and credits" }
        }
    }
}
