use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::ad_types::AdDetail;
use crate::api::ad_types::AdReading;
use crate::api::ad_types::AdReasons;
use crate::api::client::fetch_json;
use crate::api::own_types::OwnProducts;
use crate::api::post_types::Allowance;
use crate::api::post_types::PostRequest;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::MAIN_PART;
use crate::views::account::attempt::Attempt;
use crate::views::ad_page::ShowMissingAd;
use crate::views::ad_words::find_ad_image;
use crate::views::ad_words::format_ad_title;
use crate::views::ad_words::format_brand_days;
use crate::views::create::own_picture::ShowOwnPictures;
use crate::views::create::product::use_own_products;
use crate::views::create::product::ShowPostPicture;
use crate::views::create::product::ShowProductChoice;
use crate::views::create::site_picture::ShowSitePictures;
use crate::views::create::start::use_allowance;
use crate::views::create::start::use_idea_reader;
use crate::views::create::start::use_post_start;
use crate::views::create::start::ShowIdeaField;
use crate::views::create::start::ShowWriteButton;
use crate::views::create::write_stop::ShowWriteStop;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::plan::find_owner_stop;
use crate::views::plan::FoundIdea;
use crate::views::text_language::find_ad_language;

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
                (Some(Err(error)), _) if error.is_missing() => rsx! { ShowMissingAd {} },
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
    let own = use_own_products(Some(ad.id.clone()), draft);
    let has_picture_first = use_signal(|| false);
    use_effect(move || set_picture_first(own, has_picture_first));
    let (attempt, start) = use_post_start(draft, own);
    let on_read = use_idea_reader(draft, own);
    let allowance = use_allowance();
    let is_owner = use_session().can_choose_plan();
    let has_bar = find_owner_stop(allowance.as_ref(), is_owner).is_none();
    let has_reasons = reading.reasons.is_some();
    rsx! {
        ShowVersionHead { has_words: reading.has_words }
        form { class: "flex flex-col gap-7", novalidate: true, onsubmit: start,
            if has_picture_first() {
                ShowFirstPicture { own, draft }
            }
            ShowAdRow { ad: ad.clone() }
            if let Some(reasons) = reading.reasons {
                ShowReasonLines { reasons }
            }
            ShowWriteStop { allowance: allowance.clone() }
            if !has_reasons {
                ShowIdeaField { draft, own }
            }
            match own() {
                None => rsx! { ShowLoadingRows {} },
                Some(own) => rsx! { ShowProductChoice { own, draft, has_picture: !has_picture_first() } },
            }
            ShowVersionButton { attempt, allowance, on_read, has_bar }
        }
        if !reading.has_words {
            Link { to: Route::Ads { list: ListQuery::default() }, class: "py-2.5 text-center text-base font-semibold text-foreground hover:underline", "Choose a different ad" }
        }
    }
}

fn set_picture_first(own: Signal<Option<OwnProducts>>, mut has_picture_first: Signal<bool>) {
    let own = own.read();
    if own.as_ref().is_some_and(OwnProducts::must_add_picture) {
        has_picture_first.set(true);
    }
}

#[component]
fn ShowVersionHead(has_words: bool) -> Element {
    let title = if has_words {
        "Make your own version"
    } else {
        "This ad has no words that we can read"
    };
    rsx! {
        h1 { class: TITLE, "{title}" }
        if !has_words {
            p { class: QUIET, "Tell us what you like about it. We write your post from that" }
        }
    }
}

#[component]
fn ShowFirstPicture(own: Signal<Option<OwnProducts>>, draft: Signal<PostRequest>) -> Element {
    let subject = own().map(|own| own.subject).unwrap_or_default();
    if !subject.site_pictures.is_empty() {
        return rsx! {
            ShowSitePictures { subject, draft }
        };
    }
    rsx! {
        section { class: "flex flex-col gap-3", aria_label: "Picture",
            h2 { class: "text-lg font-bold leading-7 text-foreground", "Add a picture" }
            ShowOwnPictures { pictures: Vec::new(), draft }
        }
    }
}

#[component]
fn ShowVersionButton(
    attempt: Attempt,
    allowance: Option<Allowance>,
    on_read: Callback<(), FoundIdea>,
    has_bar: bool,
) -> Element {
    if has_bar {
        return rsx! {
            ShowActionBar {
                ShowWriteButton { attempt, allowance, on_read, main_class: MAIN_PART }
            }
        };
    }
    rsx! {
        ShowWriteButton { attempt, allowance, on_read }
    }
}

#[component]
fn ShowAdRow(ad: Ad) -> Element {
    rsx! {
        div { class: "flex items-center gap-4",
            ShowPostPicture { image: find_ad_image(&ad), class: "h-24 w-20" }
            div { class: "min-w-0 flex-1",
                p { class: "line-clamp-3 break-words text-base font-semibold leading-6 text-foreground", lang: find_ad_language(&ad), "{format_ad_title(&ad)}" }
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{format_brand_days(&ad)}" }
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
