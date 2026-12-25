use dioxus::prelude::*;

use crate::api::credit_types::PlanOffer;
use crate::api::public_plans::PublicPlans;
use crate::views::format::format_noun_count;
use crate::views::landing::price_words::format_offer_limits;
use crate::views::landing::price_words::format_offer_posts;
use crate::views::landing::price_words::list_questions;
use crate::views::landing::section::ShowSection;
use crate::views::plan::format_bill;
use crate::views::plan::format_plan_name;

pub const PRICE_ID: &str = "price";

#[component]
pub fn ShowPrices(plans: PublicPlans) -> Element {
    let days = format_noun_count(plans.trial_days, "day");
    rsx! {
        ShowSection {
            id: PRICE_ID,
            title: "Try it free for {days}",
            detail: "Then choose a plan, or pay nothing.",
            div { class: "grid gap-5 lg:grid-cols-2",
                for offer in plans.offers {
                    ShowOffer { key: "{offer.cents}", offer, currency: plans.currency.clone() }
                }
            }
        }
    }
}

#[component]
fn ShowOffer(offer: PlanOffer, currency: String) -> Element {
    let price = format_bill(offer.cents, &currency);
    rsx! {
        div { class: "flex flex-col gap-2 rounded-lg bg-muted p-5 lg:p-6",
            div { class: "flex flex-wrap items-end justify-between gap-x-4 text-xl font-bold leading-7 text-foreground",
                h3 { "{format_plan_name(offer.plan)}" }
                p { "{price} a month" }
            }
            p { class: "text-[1.0625rem] font-semibold leading-[1.625rem] text-foreground", "{format_offer_posts(&offer)}" }
            p { class: "text-base leading-6 text-foreground/80", "{format_offer_limits(&offer)}" }
        }
    }
}

#[component]
pub fn ShowQuestions(plans: Option<PublicPlans>, is_writer_open: bool) -> Element {
    let rows = list_questions(plans.as_ref(), is_writer_open);
    if rows.is_empty() {
        return rsx! {};
    }
    rsx! {
        ShowSection { title: "Before you start",
            div { class: "flex flex-col gap-6 lg:gap-8",
                for row in rows {
                    div { key: "{row.title}", class: "flex flex-col gap-1",
                        h3 { class: "text-lg font-semibold leading-[1.625rem] text-foreground lg:text-xl lg:leading-8", "{row.title}" }
                        p { class: "text-[1.0625rem] leading-[1.625rem] text-foreground/80 lg:text-lg lg:leading-7", "{row.answer}" }
                    }
                }
            }
        }
    }
}
