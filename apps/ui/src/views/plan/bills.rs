use dioxus::prelude::*;

use crate::api::credit_calls::load_plan_move;
use crate::api::credit_calls::start_checkout;
use crate::api::credit_calls::start_plan_move;
use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanMove;
use crate::api::credit_types::PlanOffers;
use crate::api::session::use_session;
use crate::browser::open_address;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::load_state::ShowErrorText;
use crate::views::plan::next_page::find_next_page;
use crate::views::plan::next_page::save_next_page;
use crate::views::plan::next_page::PaidWork;
use crate::views::plan::offer_words::build_first_bill;
use crate::views::plan::offer_words::build_move_bill;
use crate::views::plan::offer_words::find_new_credits;
use crate::views::plan::offer_words::Bill;
use crate::views::plan::plan_words::format_plan_start;
use crate::views::plan::BUTTON;

#[component]
pub fn ShowFirstBill(
    offers: PlanOffers,
    plan: PlanKind,
    #[props(default)] is_today: bool,
    #[props(default)] work: PaidWork,
) -> Element {
    let attempt = use_attempt();
    let offer = offers.offers.iter().find(|offer| offer.plan == plan);
    let Some(bill) = offer.map(|offer| build_first_bill(&offers, (offer, is_today))) else {
        return rsx! {};
    };
    let start = move |()| {
        let work = work.clone();
        attempt.start(async move {
            let page = start_checkout(plan, is_today).await?;
            save_next_page(&work);
            open_address(&page);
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
    #[props(default)] work: PaidWork,
) -> Element {
    let attempt = use_attempt();
    let (pages, session, toasts) = (navigator(), use_session(), use_toasts());
    let mut found = use_resource(move || load_plan_move(plan(), is_today));
    let answer = found.read().clone();
    let new_credits = find_new_credits(&offers, plan());
    let start = move |wanted: PlanMove| {
        let work = work.clone();
        attempt.start(async move {
            if let Err(error) = start_plan_move(&wanted).await {
                found.restart();
                return Err(error.into());
            }
            if let Some(credits) = new_credits.filter(|_| wanted.is_now) {
                toasts.show(
                    IconName::Check,
                    format_plan_start(wanted.plan, Some(credits)),
                );
            }
            pages.replace(find_next_page(session, &work).await);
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
        ShowActionBar { class: "gap-3 lg:static lg:self-start lg:border-0 lg:p-0",
            dl { class: "flex flex-col gap-2 text-base leading-6 lg:gap-3",
                for [label, amount] in bill.rows {
                    div { key: "{label}", class: "flex justify-between gap-4",
                        dt { class: "text-foreground/80", "{label}" }
                        dd { class: "font-semibold text-foreground", "{amount}" }
                    }
                }
            }
            ShowMainPart {
                ShowProblemBox { attempt }
                button { r#type: "button", class: BUTTON, disabled: attempt.is_running(), onclick: move |_| on_start.call(()), "{bill.button}" }
            }
            p { class: "text-center text-[0.9375rem] leading-6 text-muted-foreground", "Cancel at any time in Plan and credits" }
        }
    }
}
