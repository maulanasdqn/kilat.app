use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::credit_calls::load_credits;
use crate::api::credit_calls::load_offers;
use crate::api::credit_calls::load_own_work;
use crate::api::credit_types::PlanOffers;
use crate::api::credit_types::PlanView;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::work_types::OwnWork;
use crate::route::Route;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ASK_OWNER;
use crate::views::plan::work_words::format_end_title;
use crate::views::plan::work_words::format_first_offer;
use crate::views::plan::work_words::format_work_left;
use crate::views::plan::BUTTON;

#[derive(Clone, PartialEq)]
struct EndCard {
    plan: PlanView,
    work: OwnWork,
    offers: Option<PlanOffers>,
}

async fn load_end_card() -> Result<EndCard, ApiError> {
    let plan = load_credits().await?;
    let can_start = plan.can_pay && plan.subscription.is_none();
    let offers = if can_start {
        Some(load_offers().await?)
    } else {
        None
    };
    let work = load_own_work().await?;
    Ok(EndCard { plan, work, offers })
}

#[component]
pub fn ShowCreateEnd() -> Element {
    let answer = use_api(load_end_card);
    let found = answer.read().clone();
    match found {
        None => rsx! { div { class: "skeleton h-60 rounded-lg" } },
        Some(Err(error)) => rsx! { ShowErrorText { error } },
        Some(Ok(card)) => rsx! { ShowEndCard { card } },
    }
}

#[component]
fn ShowEndCard(card: EndCard) -> Element {
    let is_owner = use_session().can_choose_plan();
    let has_late_bill = card.plan.subscription.is_some();
    let offer = card.offers.as_ref().and_then(format_first_offer);
    let title = if has_late_bill {
        "Your plan waits for your payment".to_string()
    } else {
        format_end_title(&card.plan)
    };
    rsx! {
        div { class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-xl font-bold leading-7 text-foreground", "{title}" }
                p { class: "text-base leading-6 text-foreground/80", "{format_work_left(&card.work)}" }
            }
            if let Some([label, line]) = offer {
                Link { to: Route::Plans {}, class: BUTTON, "{label}" }
                p { class: "text-center text-[0.9375rem] leading-[1.375rem] text-foreground/80", "{line}" }
            }
            if !is_owner {
                p { class: "text-base font-semibold leading-6 text-foreground", "{ASK_OWNER}" }
            }
            if has_late_bill {
                Link { to: Route::LateBillPage {}, class: BUTTON, "Pay the open bill" }
            }
        }
    }
}
