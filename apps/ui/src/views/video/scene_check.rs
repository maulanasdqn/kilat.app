use dioxus::prelude::*;

use crate::api::post_types::ClaimChoice;
use crate::api::post_types::ClaimRequest;
use crate::api::post_types::PostClaim;
use crate::views::account::fields::FIELD;
use crate::views::create::MAIN;
use crate::views::video::check_text::build_check_text;
use crate::views::video::scene_editor::SceneEditor;
use crate::views::video::scene_saver::SaveState;
use crate::views::video::scene_words::find_claim_place;

pub const SCENE_CHECK: &str = "scene-check";
const LINE: &str = "h-12 w-full cursor-pointer rounded-lg border border-foreground/40 text-base \
    font-semibold text-foreground hover:bg-muted disabled:opacity-60";

#[component]
pub fn ShowSceneCheck(claim: PostClaim, editor: SceneEditor) -> Element {
    let mut link = use_signal(String::new);
    let mut open = editor.open;
    let is_busy = (editor.state)() == SaveState::Saving;
    let (sentence, other) = (claim.sentence.clone(), claim.sentence.clone());
    let shop_price = editor.video.read().shop_price.clone();
    let text = build_check_text(&claim, shop_price.as_deref());
    let choice = text.choice;
    let save = move |event: FormEvent| {
        event.prevent_default();
        editor.save_claim(ClaimRequest {
            sentence: sentence.clone(),
            choice,
            link: (choice == ClaimChoice::Proof).then_some(link()),
        });
    };
    let remove = move |_| {
        editor.save_claim(ClaimRequest {
            sentence: other.clone(),
            choice: ClaimChoice::Remove,
            link: None,
        });
    };
    let known = claim.clone();
    let edit = move |_| open.set(find_claim_place(&editor.video.read(), &known));
    rsx! {
        form { id: SCENE_CHECK, tabindex: "-1", class: "flex flex-col gap-3 rounded-lg border border-warning p-4", novalidate: true, onsubmit: save,
            ShowCheckWords { sentence: claim.sentence.clone(), new_sentence: text.new_sentence, title: text.title, note: text.note }
            if claim.needs_link {
                input { class: "{FIELD} placeholder:text-muted-foreground", r#type: "text", inputmode: "url", autocapitalize: "none", aria_label: "Link to the proof", placeholder: "https://", value: "{link}", oninput: move |event| link.set(event.value()) }
            }
            button { r#type: "submit", class: MAIN, disabled: is_busy, "{text.label}" }
            button { r#type: "button", class: LINE, disabled: is_busy, onclick: edit, "Change the words" }
            button { r#type: "button", class: LINE, disabled: is_busy, onclick: remove, "Remove the sentence" }
        }
    }
}

#[component]
fn ShowCheckWords(
    sentence: String,
    new_sentence: Option<String>,
    title: &'static str,
    note: String,
) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            h2 { class: "text-base font-semibold leading-6 text-warning", "{title}" }
            p { class: "break-words text-base font-semibold leading-6 text-foreground", "{sentence}" }
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{note}" }
            if let Some(new) = new_sentence {
                p { class: "break-words text-base leading-6 text-foreground", "New: {new}" }
            }
        }
    }
}
