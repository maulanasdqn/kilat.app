use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::added_calls::save_ad_words;
use crate::api::added_calls::AddedAd;
use crate::api::early::use_page_api;
use crate::api::folder_calls::save_to_last;
use crate::api::media::build_small_source;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::ad_words::find_ad_brand;
use crate::views::ad_words::ADDED_SOURCE;
use crate::views::bookmark_drafts::build_ad_bookmark;
use crate::views::create::AREA;
use crate::views::folders::add_ad::FIELD;
use crate::views::folders::add_ad::HELP;
use crate::views::folders::add_ad::LABEL;
use crate::views::folders::link_words::format_found_run;
use crate::views::folders::screenshot::ShowScreenshotButton;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;
use crate::views::saved_items::use_saved_items;
use crate::views::saved_items::SavedItems;
use crate::views::text_language::find_ad_language;

const PICTURE_FIELD: &str = "ad-picture";
const LOADS: &str = "Your screenshot loads…";

#[component]
pub fn ShowAddedAd(id: ReadSignal<String>) -> Element {
    let added = use_page_api::<AddedAd>(move || format!("/ads/added/{id}"));
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-1 flex-col gap-5",
            ShowAddLink {}
            match &*added.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! {
                    h1 { class: TITLE, "You do not have this ad" }
                    p { class: "text-base leading-6 text-muted-foreground", "Go back and add it again" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                Some(Ok(found)) if found.has_words => rsx! { ShowFoundAd { key: "{found.ad.id}", ad: found.ad.clone() } },
                Some(Ok(found)) => rsx! { ShowAdForm { key: "{found.ad.id}", ad: found.ad.clone() } },
            }
        }
    }
}

#[component]
fn ShowAddLink() -> Element {
    let to = Route::AddAd {
        list: ListQuery::default(),
    };
    let target = to.clone();
    rsx! {
        Link { to, onclick: move |_| { navigator().replace(target.clone()); }, onclick_only: true, class: "inline-flex w-fit items-center gap-2 py-2.5 text-base font-semibold text-foreground hover:underline",
            ShowIcon { name: IconName::ArrowLeft }
            "Add an ad"
        }
    }
}

async fn save_ad(ad: &Ad, saved: SavedItems) -> Result<(), Problem> {
    let item = save_to_last(&build_ad_bookmark(ad)).await?;
    saved.add(item.bookmark.build_saved());
    navigator().replace(Route::Board { id: item.folder.id });
    Ok(())
}

#[component]
fn ShowFoundAd(ad: Ad) -> Element {
    let saved = use_saved_items();
    let attempt = use_attempt();
    let pictures = use_attempt();
    let is_running = attempt.is_running();
    let alt = format!("Picture of the ad from {}", find_ad_brand(&ad));
    let shown = ad.clone();
    let image = ad.image_source();
    let start = move |_| {
        let ad = ad.clone();
        attempt.start(async move { save_ad(&ad, saved).await });
    };
    rsx! {
        h1 { class: TITLE, "Is this the ad?" }
        if let Some(image) = image {
            img { class: "max-h-72 w-full rounded-lg bg-muted object-contain", src: "{image}", alt }
        }
        ShowFoundWords { ad: shown }
        ShowActionBar { class: "mt-auto gap-3",
            ShowMainPart {
                ShowProblemBox { attempt }
                ShowProblemBox { attempt: pictures }
                button { r#type: "button", class: MAIN, disabled: is_running, onclick: start,
                    if is_running { "Saving…" } else { "Save this ad" }
                }
            }
            ShowScreenshotButton { id: PICTURE_FIELD, class: SECOND, label: "No, use a screenshot", attempt: pictures, on_add: move |added: AddedAd| { navigator().replace(Route::AddedAd { id: added.ad.id }); },
                if pictures.is_running() { "{LOADS}" } else { "No, use a screenshot" }
            }
        }
    }
}

#[component]
fn ShowFoundWords(ad: Ad) -> Element {
    let brand = find_ad_brand(&ad);
    let run = format_found_run(&ad);
    let lang = find_ad_language(&ad);
    let words = ad.body.unwrap_or(ad.title);
    rsx! {
        div { class: "flex flex-col gap-3",
            div { class: "flex flex-col",
                p { class: "break-words text-lg font-bold leading-7 text-foreground", "{brand}" }
                p { class: HELP, "{run}" }
            }
            p { class: "whitespace-pre-line break-words text-base leading-6 text-foreground", lang, "{words}" }
        }
    }
}

#[component]
fn ShowAdForm(ad: Ad) -> Element {
    let saved = use_saved_items();
    let attempt = use_attempt();
    let pictures = use_attempt();
    let picture = use_signal(|| ad.image_source());
    let mut brand = use_signal(|| ad.brand.clone().unwrap_or_default());
    let mut words = use_signal(|| ad.body.clone().unwrap_or_default());
    let is_running = attempt.is_running();
    let id = ad.id.clone();
    let start = move |_| {
        let id = id.clone();
        attempt.start(async move {
            let added = save_ad_words(&id, (&brand.peek().clone(), &words.peek().clone())).await?;
            save_ad(&added.ad, saved).await
        });
    };
    rsx! {
        h1 { class: TITLE, "What does the ad say?" }
        ShowFormPicture { id: ad.id.clone(), is_own: ad.source == ADDED_SOURCE, picture, pictures }
        div { class: "flex flex-col gap-2",
            label { r#for: "ad-brand", class: LABEL, "Brand" }
            input { id: "ad-brand", class: FIELD, r#type: "text", autocomplete: "off", maxlength: 120, value: "{brand}", oninput: move |event| brand.set(event.value()) }
        }
        div { class: "flex flex-col gap-2",
            label { r#for: "ad-words", class: LABEL, "Words of the ad" }
            textarea { id: "ad-words", aria_describedby: "ad-words-help", class: AREA, rows: 4, maxlength: 5000, value: "{words}", oninput: move |event| words.set(event.value()) }
            p { id: "ad-words-help", class: HELP, "kilat writes your version from these words" }
        }
        ShowActionBar { class: "mt-auto gap-3",
            ShowMainPart {
                ShowProblemBox { attempt }
                button { r#type: "button", class: MAIN, disabled: is_running || pictures.is_running(), onclick: start,
                    if is_running { "Saving…" } else { "Save this ad" }
                }
            }
        }
    }
}

#[component]
fn ShowFormPicture(
    id: String,
    is_own: bool,
    picture: Signal<Option<String>>,
    pictures: Attempt,
) -> Element {
    let source = picture().map(build_small_source);
    let mut is_changed = use_signal(|| is_own);
    let (line, action) = match (&source, is_changed()) {
        _ if pictures.is_running() => (LOADS, "Change"),
        (None, _) => ("This ad has no picture", "Add"),
        (Some(_), true) => ("Your screenshot", "Change"),
        (Some(_), false) => ("Picture of the ad", "Change"),
    };
    let spoken = match action {
        "Add" => "Add a picture",
        _ => "Change the picture",
    };
    let set_picture = move |added: AddedAd| {
        picture.set(added.ad.image_source());
        is_changed.set(true);
    };
    rsx! {
        div { class: "flex items-center gap-4",
            div { class: "grid size-16 shrink-0 place-items-center overflow-hidden rounded-lg bg-muted text-muted-foreground",
                if let Some(source) = source {
                    img { class: "size-full object-cover", src: "{source}", alt: "" }
                } else {
                    ShowIcon { name: IconName::Image, class: "size-5" }
                }
            }
            p { role: "status", class: "min-w-0 flex-1 text-base leading-6 text-foreground", "{line}" }
            ShowScreenshotButton { id: PICTURE_FIELD, class: "inline-flex min-h-11 items-center rounded-md text-base font-semibold text-foreground hover:underline", label: spoken, ad_id: id, attempt: pictures, on_add: set_picture, "{action}" }
        }
        ShowProblemBox { attempt: pictures }
    }
}
