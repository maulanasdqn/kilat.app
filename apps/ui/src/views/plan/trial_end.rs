use dioxus::prelude::*;

use crate::api::credit_calls::load_offers;
use crate::api::credit_calls::load_own_work;
use crate::api::credit_types::PlanOffers;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::work_types::OwnWork;
use crate::api::work_types::WorkImage;
use crate::route::Route;
use crate::views::account::work_link::ShowWorkLink;
use crate::views::create::ShowPostPicture;
use crate::views::load_state::ShowErrorText;
use crate::views::plan::bills::ShowFirstBill;
use crate::views::plan::plan_words::format_bill;
use crate::views::plan::plan_words::format_plan_name;
use crate::views::plan::work_words::format_made_work;
use crate::views::plan::work_words::format_plan_advice;
use crate::views::plan::work_words::format_rival_news;
use crate::views::plan::work_words::WordPair;

const LINK: &str = "inline-flex min-h-11 items-center text-base font-semibold text-foreground \
    hover:underline";

#[component]
pub fn ShowTrialEnd() -> Element {
    let session = use_session();
    let answer = use_api(|| async { Ok((load_own_work().await?, load_offers().await?)) });
    use_effect(move || {
        spawn(session.save_end_seen());
    });
    let found = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-7",
            div { class: "flex flex-col gap-2",
                h1 { class: "text-3xl font-bold tracking-tight text-foreground", "Your trial ended. Your work is still here" }
                p { class: "text-base leading-6 text-foreground/80", "You can read and download all of it" }
                ShowWorkLink {}
            }
            match found {
                None => rsx! {
                    div { class: "skeleton h-20 rounded-lg" }
                    div { class: "skeleton h-20 rounded-lg" }
                    div { class: "skeleton h-36 rounded-lg" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok((work, offers))) => rsx! { ShowEndContent { work, offers } },
            }
            div { class: "flex items-center justify-between gap-4",
                Link { to: Route::Plans {}, class: LINK, "Compare the plans" }
                Link { to: Route::Create {}, class: LINK, "See my work" }
            }
        }
    }
}

#[component]
fn ShowEndContent(work: OwnWork, offers: PlanOffers) -> Element {
    let made = format_made_work(&work, offers.days);
    let has_open_ads = work.has_open_ads;
    let mut rows = offers.offers.iter();
    let first = rows.next();
    let offer = rows
        .find(|offer| Some(offer.plan) == offers.advice)
        .or(first)
        .cloned();
    rsx! {
        if let Some(words) = made {
            ShowEndRow { words, image: work.image }
        }
        if let Some(news) = work.news {
            ShowEndRow { words: format_rival_news(&news, has_open_ads), image: news.image }
        }
        if let Some(offer) = offer {
            div { class: "flex flex-col gap-1 border-t border-border pt-6",
                div { class: "flex items-center justify-between gap-4 text-foreground",
                    h2 { class: "text-xl font-bold", "{format_plan_name(offer.plan)}" }
                    p { class: "text-lg font-semibold", "{format_bill(offer.cents, &offers.currency)} a month" }
                }
                p { class: "text-base leading-6 text-foreground/80", "{format_plan_advice(&offers, &offer)}" }
            }
            div { class: "contents lg:grid",
                ShowFirstBill { offers, plan: offer.plan }
            }
        }
    }
}

#[component]
fn ShowEndRow(words: WordPair, image: Option<WorkImage>) -> Element {
    let [title, line] = words;
    let image = image.and_then(|image| image.find_source());
    rsx! {
        div { class: "flex items-center gap-4",
            ShowPostPicture { image, class: "size-20 bg-muted" }
            div { class: "flex min-w-0 flex-col gap-1",
                p { class: "break-words text-lg font-semibold leading-6 text-foreground", "{title}" }
                p { class: "text-[0.9375rem] leading-[1.375rem] text-foreground/80", "{line}" }
            }
        }
    }
}
