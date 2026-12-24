use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::ad_types::AdDetail;
use crate::api::client::fetch_json;
use crate::api::post_types::AdReading;
use crate::api::post_types::AdReasons;
use crate::api::post_types::PostRequest;
use crate::api::session::use_api;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::ad_words::find_ad_brand;
use crate::views::ad_words::find_ad_image;
use crate::views::ad_words::format_ad_title;
use crate::views::create::product::use_own_products;
use crate::views::create::product::ShowPostPicture;
use crate::views::create::product::ShowProductChoice;
use crate::views::create::start::use_post_start;
use crate::views::create::start::ShowIdeaField;
use crate::views::create::start::ShowWriteButton;
use crate::views::format::format_noun_count;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;

const TITLE: &str = "text-2xl font-bold leading-8 tracking-tight text-foreground";
const QUIET: &str = "text-base leading-6 text-muted-foreground";

#[component]
pub fn ShowMakeVersion(id: ReadSignal<String>) -> Element {
    let detail = use_api(move || {
        let path = format!("/ads/{id}");
        async move { fetch_json::<AdDetail>(&path).await }
    });
    let reading = use_api(move || {
        let path = format!("/ads/{id}/reasons");
        async move { fetch_json::<AdReading>(&path).await }
    });
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-7",
            ShowBackLink { to: Route::AdPage { id: id() }, label: "Back" }
            match (&*detail.read(), &*reading.read()) {
                (Some(Err(error)), _) | (_, Some(Err(error))) => rsx! { ShowErrorText { error: error.clone() } },
                (Some(Ok(found)), None) => rsx! {
                    h1 { class: TITLE, "Make your own version" }
                    ShowAdRow { ad: found.ad.clone() }
                    p { role: "status", class: QUIET, "kilat reads the ad…" }
                    ShowLoadingRows {}
                },
                (Some(Ok(found)), Some(Ok(reading))) => rsx! { ShowVersionForm { ad: found.ad.clone(), reading: reading.clone() } },
                (None, _) => rsx! { ShowLoadingRows {} },
            }
        }
    }
}

#[component]
fn ShowVersionForm(ad: Ad, reading: AdReading) -> Element {
    let ad_id = ad.id.clone();
    let draft = use_signal(|| PostRequest {
        ad_id: Some(ad_id.clone()),
        ..PostRequest::default()
    });
    let own = use_own_products(Some(ad.id.clone()));
    let first = own
        .read()
        .as_ref()
        .and_then(|own| own.products.first()?.id.clone());
    let mut draft_product = draft;
    use_effect(use_reactive!(|first| {
        if draft_product.peek().product_id.is_none() && first.is_some() {
            draft_product.write().product_id = first;
        }
    }));
    let (attempt, start) = use_post_start(draft, own);
    let has_reasons = reading.reasons.is_some();
    let title = if reading.has_words {
        "Make your own version"
    } else {
        "This ad has no words that we can read"
    };
    rsx! {
        h1 { class: TITLE, "{title}" }
        if !reading.has_words {
            p { class: QUIET, "Tell us what you like about it. We write your post from that" }
        }
        ShowAdRow { ad: ad.clone() }
        if let Some(reasons) = reading.reasons {
            ShowReasonLines { reasons }
        }
        form { class: "flex flex-col gap-6", novalidate: true, onsubmit: start,
            if !has_reasons {
                ShowIdeaField { draft }
            }
            match own() {
                None => rsx! { ShowLoadingRows {} },
                Some(own) => rsx! { ShowProductChoice { own, draft } },
            }
            div { class: "sticky bottom-0 z-20 -mx-4 flex flex-col gap-3 border-t border-border bg-background px-4 pb-3 pt-3 sm:mx-0 sm:px-0",
                ShowWriteButton { attempt }
            }
        }
        if !reading.has_words {
            Link { to: Route::Ads { list: ListQuery::default() }, class: "py-2.5 text-center text-base font-semibold text-foreground hover:underline", "Choose a different ad" }
        }
    }
}

#[component]
fn ShowAdRow(ad: Ad) -> Element {
    let days = ad.days_running.filter(|days| *days > 0);
    let days = days.map_or_else(String::new, |days| {
        format!(", {}", format_noun_count(days, "day"))
    });
    rsx! {
        div { class: "flex items-center gap-4",
            ShowPostPicture { image: find_ad_image(&ad), class: "h-24 w-20" }
            div { class: "min-w-0 flex-1",
                p { class: "line-clamp-3 break-words text-base font-semibold leading-6 text-foreground", "{format_ad_title(&ad)}" }
                p { class: "text-[15px] leading-6 text-muted-foreground", "{find_ad_brand(&ad)}{days}" }
            }
        }
    }
}

#[component]
fn ShowReasonLines(reasons: AdReasons) -> Element {
    let lines = [reasons.start, reasons.offer, reasons.last_sentence];
    rsx! {
        section { class: "flex flex-col gap-3 rounded-lg bg-muted p-5",
            h2 { class: "text-lg font-bold leading-7 text-foreground", "We think this works because" }
            ul { class: "flex list-disc flex-col gap-2 pl-5 text-base leading-6 text-foreground",
                for line in lines.into_iter().filter(|line| !line.is_empty()) {
                    li { key: "{line}", "{line}" }
                }
            }
        }
    }
}
