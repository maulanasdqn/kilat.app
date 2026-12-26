use dioxus::prelude::*;

use crate::api::credit_calls::load_offers;
use crate::api::credit_types::EndReason;
use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanOffers;
use crate::api::public_settings::use_public_settings;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::browser::show_part;
use crate::browser::wait_for_millis;
use crate::views::plan::bills::ShowMoveBill;
use crate::views::plan::end_words::build_smaller_offer;
use crate::views::plan::end_words::find_smaller_plan;
use crate::views::plan::end_words::find_stay_offer;
use crate::views::plan::end_words::StayOffer;
use crate::views::plan::end_words::StayState;
use crate::views::plan::end_words::REASONS;
use crate::views::plan::plan_words::format_plan_name;
use crate::views::plan::OUTLINE;

const OFFER_ID: &str = "stay-offer";
const RETURN: &str = "min-h-11 cursor-pointer self-start text-base font-semibold \
    text-foreground underline underline-offset-4";

type SmallerPlan = (PlanOffers, PlanKind);

fn find_smaller(offers: PlanOffers, brands: i64) -> Option<(StayOffer, SmallerPlan)> {
    let offer = find_smaller_plan(&offers, brands)?.clone();
    let words = build_smaller_offer(&offers, &offer);
    Some((words, (offers, offer.plan)))
}

#[component]
pub fn ShowEndQuestion(
    is_closed: bool,
    reason: Signal<Option<EndReason>>,
    on_smaller: EventHandler<SmallerPlan>,
) -> Element {
    let session = use_session();
    let answer = use_api(load_offers);
    let offers = answer.read().as_ref().and_then(|found| found.clone().ok());
    let state = StayState {
        can_write: session.can_write() && !is_closed,
        has_help: use_public_settings().support_email.is_some(),
    };
    let has_price = reason() == Some(EndReason::HighPrice) && !is_closed;
    let offers = offers.filter(|_| has_price);
    let smaller = offers.and_then(|offers| find_smaller(offers, session.count_brands()));
    let other = reason().and_then(|reason| find_stay_offer(reason, state));
    rsx! {
        section { class: "flex flex-col gap-4",
            ShowReasonField { reason }
            div { id: OFFER_ID, class: "scroll-mb-4", aria_live: "polite",
                if let Some((offer, plan)) = smaller {
                    ShowStayCard { offer: offer.clone(),
                        button { r#type: "button", class: OUTLINE, onclick: move |_| on_smaller.call(plan.clone()), "{offer.button}" }
                    }
                } else if let Some(offer) = other {
                    ShowStayCard { offer: offer.clone(),
                        Link { to: offer.page.clone(), class: OUTLINE, "{offer.button}" }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowReasonField(reason: Signal<Option<EndReason>>) -> Element {
    rsx! {
        fieldset { class: "flex flex-col",
            legend { class: "mb-1 text-xl font-bold text-foreground", "Why do you want to stop?" }
            p { class: "mb-3 text-base leading-6 text-foreground/80", "You can cancel without an answer" }
            div { class: "flex flex-wrap gap-2",
                for (value, label) in REASONS {
                    ShowReason { key: "{label}", label, value, reason }
                }
            }
        }
    }
}

#[component]
fn ShowReason(
    label: &'static str,
    value: EndReason,
    mut reason: Signal<Option<EndReason>>,
) -> Element {
    let is_chosen = reason() == Some(value);
    let look = if is_chosen {
        "border-primary bg-primary text-primary-foreground"
    } else {
        "border-foreground/40 text-foreground hover:bg-muted"
    };
    rsx! {
        label { class: "relative flex min-h-11 cursor-pointer items-center rounded-lg border px-4 text-base font-semibold focus-within:ring-2 focus-within:ring-ring focus-within:ring-offset-2 focus-within:ring-offset-background {look}",
            input { class: "sr-only", r#type: "radio", name: "end-reason", checked: is_chosen, onchange: move |_| {
                reason.set(Some(value));
                spawn(async move {
                    wait_for_millis(80).await;
                    show_part(OFFER_ID);
                });
            } }
            "{label}"
        }
    }
}

#[component]
fn ShowStayCard(offer: StayOffer, children: Element) -> Element {
    rsx! {
        div { class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            div { class: "flex flex-col gap-1",
                h3 { class: "text-lg font-bold leading-7 text-foreground", "{offer.title}" }
                p { class: "text-base leading-6 text-foreground/80", "{offer.line}" }
            }
            {children}
        }
    }
}

#[component]
pub fn ShowSmallerPlan(wanted: SmallerPlan, on_return: EventHandler<()>) -> Element {
    let (offers, plan) = wanted;
    let name = format_plan_name(plan);
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { tabindex: "-1", class: "text-3xl font-bold tracking-tight text-foreground outline-none",
                onmounted: move |event| async move { let _ = event.set_focus(true).await; },
                "Move to {name}"
            }
            p { class: "text-base leading-6 text-foreground/80", "Your posts, your saved ads and your brand stay the same" }
        }
        ShowMoveBill { offers, plan }
        button { r#type: "button", class: RETURN, onclick: move |_| on_return.call(()), "Back to cancel" }
    }
}
