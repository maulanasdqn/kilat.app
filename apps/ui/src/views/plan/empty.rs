use dioxus::prelude::*;

use crate::api::credit_calls::load_credits;
use crate::api::credit_calls::load_offers;
use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanOffers;
use crate::api::credit_types::PlanView;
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
use crate::views::plan::empty_words::format_empty_title;
use crate::views::plan::empty_words::format_offer_choice;
use crate::views::plan::empty_words::format_wait_choice;
use crate::views::plan::empty_words::is_empty;
use crate::views::plan::empty_words::list_open_offers;
use crate::views::plan::offer_words::format_offer_content;
use crate::views::plan::plan_words::format_bill;
use crate::views::plan::BUTTON;

const IDEA_SAVED: &str = "The idea is saved. You did not pay for anything";

#[component]
pub fn ShowEmptyCredits() -> Element {
    if use_session().can_choose_plan() {
        return rsx! { ShowPlanWays {} };
    }
    rsx! { ShowCredits {} }
}

#[component]
fn ShowPlanWays() -> Element {
    let answer = use_api(|| async {
        let plan = load_credits().await?;
        Ok((plan, load_offers().await?))
    });
    let found = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to: Route::Create {}, label: "Back" }
            match found {
                None => rsx! {
                    div { class: "skeleton h-20 rounded-lg" }
                    div { class: "skeleton h-24 rounded-lg" }
                    div { class: "skeleton h-24 rounded-lg" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok((plan, offers))) => rsx! { ShowWaysOn { plan, offers } },
            }
        }
    }
}

#[component]
fn ShowWaysOn(plan: PlanView, offers: PlanOffers) -> Element {
    if !is_empty(&plan) {
        return rsx! { ShowFullCredits { plan } };
    }
    let open = list_open_offers(&plan, &offers);
    let first = open.first().map(|offer| offer.plan);
    let mut chosen = use_signal(|| first);
    let title = format_empty_title(&plan);
    let [wait, detail] = format_wait_choice(&plan);
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "{title}" }
            p { class: "text-base leading-6 text-foreground/80", "{IDEA_SAVED}" }
        }
        ShowTeamIdea { asked: offers.asked.clone() }
        div { role: "radiogroup", aria_label: "What do you want to do?", class: "flex flex-col gap-3",
            for offer in open {
                ShowChoiceRow {
                    key: "{offer.cents}",
                    group: "way",
                    label: format_offer_choice(&plan, &offer),
                    price: format!("{} a month", format_bill(offer.cents, &offers.currency)),
                    is_chosen: chosen() == Some(offer.plan),
                    on_choice: move |()| chosen.set(Some(offer.plan)),
                    span { class: "text-base leading-6 text-foreground/80", "{format_offer_content(&offer, false)}" }
                }
            }
            ShowChoiceRow { group: "way", label: wait, is_chosen: chosen().is_none(), on_choice: move |()| chosen.set(None),
                span { class: "text-base leading-6 text-foreground/80", "{detail}" }
            }
        }
        ShowChosenWay { plan: chosen(), offers }
    }
}

#[component]
fn ShowFullCredits(plan: PlanView) -> Element {
    rsx! {
        h1 { class: "text-3xl font-bold tracking-tight text-foreground", "{format_empty_title(&plan)}" }
        Link { to: Route::Create {}, class: BUTTON, "Write a post" }
    }
}

#[component]
fn ShowChosenWay(plan: Option<PlanKind>, offers: PlanOffers) -> Element {
    let Some(plan) = plan else {
        return rsx! {
            Link { to: Route::Create {}, class: BUTTON, "Back to my posts" }
        };
    };
    if offers.current.is_none() {
        return rsx! {
            ShowFirstBill { offers, plan, is_today: true }
        };
    }
    rsx! {
        ShowMoveBill { offers, plan, is_today: true }
    }
}
