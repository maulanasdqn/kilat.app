use dioxus::prelude::*;

use crate::api::credit_calls::load_offers;
use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanOffer;
use crate::api::credit_types::PlanOffers;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::load_state::ShowErrorText;
use crate::views::plan::asked_idea::ShowTeamIdea;
use crate::views::plan::bills::ShowFirstBill;
use crate::views::plan::bills::ShowMoveBill;
use crate::views::plan::choice_row::ShowChoiceRow;
use crate::views::plan::credits_page::ShowCredits;
use crate::views::plan::offer_words::find_brand_plan;
use crate::views::plan::offer_words::find_roomy_plan;
use crate::views::plan::offer_words::format_offer_advice;
use crate::views::plan::offer_words::format_offer_content;
use crate::views::plan::offer_words::format_offer_line;
use crate::views::plan::offer_words::format_plans_title;
use crate::views::plan::offer_words::list_offer_parts;
use crate::views::plan::plan_words::format_bill;
use crate::views::plan::plan_words::format_plan_name;
use crate::views::plan::BUTTON;

const STRONG: &str = "text-base font-semibold leading-6 text-foreground";

fn find_first_choice(offers: &PlanOffers, (for_brand, brands): (bool, i64)) -> PlanKind {
    if let Some(plan) = find_brand_plan(offers).filter(|_| for_brand) {
        return plan;
    }
    let current = offers.current.filter(|_| !offers.is_ending);
    let mut others = offers.offers.iter().map(|offer| offer.plan);
    match current {
        Some(current) => others.find(|plan| *plan != current),
        None => offers.current.or_else(|| find_roomy_plan(offers, brands)),
    }
    .unwrap_or(PlanKind::Starter)
}

#[component]
pub fn ShowPlans() -> Element {
    if use_session().can_choose_plan() {
        return rsx! { ShowPlanChoice {} };
    }
    rsx! { ShowCredits {} }
}

#[component]
pub fn ShowBrandPlans() -> Element {
    if use_session().can_choose_plan() {
        return rsx! { ShowPlanChoice { for_brand: true } };
    }
    rsx! { ShowCredits {} }
}

#[component]
fn ShowPlanChoice(#[props(default)] for_brand: bool) -> Element {
    let answer = use_api(load_offers);
    let found = answer.read().clone();
    let back = if for_brand {
        Route::NewBrand {}
    } else {
        Route::Credits {}
    };
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6 lg:max-w-5xl",
            ShowBackLink { to: back, label: "Back" }
            match found {
                None => rsx! {
                    div { class: "skeleton h-20 rounded-lg" }
                    div { class: "skeleton h-36 rounded-lg" }
                    div { class: "skeleton h-36 rounded-lg" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(offers)) if offers.is_late => rsx! { ShowLatePlans {} },
                Some(Ok(offers)) => rsx! { ShowPlanForm { offers, for_brand } },
            }
        }
    }
}

#[component]
fn ShowLatePlans() -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "Pay the open bill first" }
            p { class: "text-base leading-6 text-foreground/80", "Your last payment did not work. After it works, you can change your plan" }
        }
        Link { to: Route::LateBillPage {}, class: BUTTON, "See the open bill" }
    }
}

#[component]
fn ShowPlanTitle(offers: PlanOffers, for_brand: bool) -> Element {
    let title = format_plans_title(&offers, for_brand);
    let line = format_offer_line(&offers);
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "{title}" }
            p { class: "text-base leading-6 text-muted-foreground", "{line}" }
        }
    }
}

#[component]
fn ShowPlanForm(offers: PlanOffers, for_brand: bool) -> Element {
    let brands = use_session().count_brands();
    let mut chosen = use_signal(|| find_first_choice(&offers, (for_brand, brands)));
    rsx! {
        ShowPlanTitle { offers: offers.clone(), for_brand }
        ShowTeamIdea { asked: offers.asked.clone() }
        div { class: "flex flex-col gap-6 lg:grid lg:grid-cols-[1fr_20rem] lg:gap-12",
            div { class: "flex flex-col gap-6",
                div { role: "radiogroup", aria_label: "Plans", class: "grid gap-3 lg:grid-cols-2 lg:gap-5",
                    for offer in offers.offers.clone() {
                        ShowChoiceRow {
                            key: "{offer.cents}",
                            group: "plan",
                            is_card: true,
                            label: format_plan_name(offer.plan),
                            price: format!("{} a month", format_bill(offer.cents, &offers.currency)),
                            is_chosen: chosen() == offer.plan,
                            on_choice: move |()| chosen.set(offer.plan),
                            ShowOfferLines { offers: offers.clone(), offer: offer.clone(), brands }
                        }
                    }
                }
                p { class: "text-base leading-6 text-muted-foreground", "Both plans let you look at all ads and save them, with no limit" }
            }
            if offers.current.is_none() {
                ShowFirstBill { offers, plan: chosen(), for_brand }
            } else if offers.current == Some(chosen()) && !offers.is_ending {
                p { role: "status", class: "text-center text-base font-semibold text-foreground", "You have {format_plan_name(chosen())} now" }
            } else {
                ShowMoveBill { offers, plan: chosen, for_brand }
            }
        }
    }
}

#[component]
fn ShowOfferLines(offers: PlanOffers, offer: PlanOffer, brands: i64) -> Element {
    let has_brands = offers.has_more_brands();
    let advice = format_offer_advice(&offers, (offer.plan, brands));
    rsx! {
        if offers.current == Some(offer.plan) {
            span { class: STRONG, "Your plan" }
        }
        ShowOfferContent { offer, has_brands }
        if let Some(advice) = advice {
            span { class: STRONG, "{advice}" }
        }
    }
}

#[component]
fn ShowOfferContent(offer: PlanOffer, has_brands: bool) -> Element {
    rsx! {
        span { class: "text-base leading-6 text-foreground/80 lg:hidden", "{format_offer_content(&offer, has_brands)}" }
        span { class: "hidden flex-col gap-2 py-2 text-base leading-6 text-foreground/80 lg:flex",
            for part in list_offer_parts(&offer, has_brands) {
                span { key: "{part}", "{part}" }
            }
        }
    }
}
