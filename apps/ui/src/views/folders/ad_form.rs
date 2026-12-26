use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::added_calls::save_ad_words;
use crate::api::word_store::build_added_key;
use crate::api::word_store::delete_words;
use crate::api::word_store::load_words;
use crate::api::word_store::save_words;
use crate::api::word_store::StoredAd;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::ad_words::ADDED_SOURCE;
use crate::views::create::AREA;
use crate::views::folders::add_ad::FIELD;
use crate::views::folders::add_ad::HELP;
use crate::views::folders::add_ad::LABEL;
use crate::views::folders::added_ad::save_ad;
use crate::views::folders::form_picture::ShowFormPicture;
use crate::views::folders::form_picture::ShowLargePicture;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;
use crate::views::saved_items::use_saved_items;

const COLUMNS: &str = "lg:grid lg:flex-none lg:grid-cols-2 lg:items-start lg:gap-x-10";
const ONE_COLUMN: &str = "lg:mx-auto lg:w-full lg:max-w-2xl";

fn use_stored_ad(
    id: &str,
    (mut brand, mut words): (Signal<String>, Signal<String>),
) -> Callback<()> {
    let key = build_added_key(id);
    let wanted = key.clone();
    use_hook(move || {
        spawn(async move {
            if let Some(stored) = load_words::<StoredAd>(&wanted).await {
                brand.set(stored.brand);
                words.set(stored.words);
            }
        });
    });
    use_callback(move |()| {
        let stored = StoredAd {
            brand: brand.peek().clone(),
            words: words.peek().clone(),
        };
        save_words(&key, &stored);
    })
}

#[component]
pub fn ShowAdForm(ad: Ad) -> Element {
    let saved = use_saved_items();
    let attempt = use_attempt();
    let pictures = use_attempt();
    let picture = use_signal(|| ad.image_source());
    let brand = use_signal(|| ad.brand.clone().unwrap_or_default());
    let words = use_signal(|| ad.body.clone().unwrap_or_default());
    let has_picture = picture().is_some();
    let columns = if has_picture { COLUMNS } else { ONE_COLUMN };
    let is_running = attempt.is_running();
    let id = ad.id.clone();
    let store = use_stored_ad(&ad.id, (brand, words));
    let start = move |_| {
        let id = id.clone();
        attempt.start(async move {
            let added = save_ad_words(&id, (&brand.peek().clone(), &words.peek().clone())).await?;
            delete_words(&build_added_key(&id));
            save_ad(&added.ad, saved).await
        });
    };
    rsx! {
        div { class: "flex flex-1 flex-col gap-5 {columns}",
            ShowLargePicture { picture }
            div { class: "flex flex-1 flex-col gap-5",
                h1 { class: TITLE, "What does the ad say?" }
                ShowFormPicture { id: ad.id.clone(), is_own: ad.source == ADDED_SOURCE, picture, pictures }
                ShowAdFields { brand, words, on_typed: store }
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
    }
}

#[component]
fn ShowAdFields(
    brand: Signal<String>,
    words: Signal<String>,
    on_typed: EventHandler<()>,
) -> Element {
    let set_text = move |mut field: Signal<String>, text: String| {
        field.set(text);
        on_typed.call(());
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            label { r#for: "ad-brand", class: LABEL, "Brand" }
            input { id: "ad-brand", class: FIELD, r#type: "text", autocomplete: "off", maxlength: 120, value: "{brand}", oninput: move |event| set_text(brand, event.value()) }
        }
        div { class: "flex flex-col gap-2",
            label { r#for: "ad-words", class: LABEL, "Words of the ad" }
            textarea { id: "ad-words", aria_describedby: "ad-words-help", class: AREA, rows: 4, maxlength: 5000, value: "{words}", oninput: move |event| set_text(words, event.value()) }
            p { id: "ad-words-help", class: HELP, "kilat writes your version from these words" }
        }
    }
}
