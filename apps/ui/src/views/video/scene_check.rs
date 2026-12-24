use dioxus::prelude::*;

use crate::api::post_types::ClaimChoice;
use crate::api::post_types::ClaimRequest;
use crate::api::post_types::PostClaim;
use crate::views::account::fields::FIELD;
use crate::views::create::MAIN;
use crate::views::video::scene_editor::SceneEditor;
use crate::views::video::scene_saver::SaveState;
use crate::views::video::scene_words::find_claim_place;

const OWN_NOTE: &str = "You wrote this. Your shop page does not say it yet";
const LINK_NOTE: &str = "This is a promise about health or money. A link must show it";
const LINE: &str = "h-12 w-full cursor-pointer rounded-lg border border-foreground/40 text-base \
    font-semibold text-foreground hover:bg-muted disabled:opacity-60";

#[component]
pub fn ShowSceneCheck(claim: PostClaim, editor: SceneEditor) -> Element {
    let mut link = use_signal(String::new);
    let mut open = editor.open;
    let is_busy = (editor.state)() == SaveState::Saving;
    let (sentence, other) = (claim.sentence.clone(), claim.sentence.clone());
    let (choice, label, note) = if claim.needs_link {
        (ClaimChoice::Proof, "Save the link", LINK_NOTE)
    } else {
        (ClaimChoice::Yes, "Yes, it is true", OWN_NOTE)
    };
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
        form { class: "flex flex-col gap-3 rounded-lg border border-warning p-4", novalidate: true, onsubmit: save,
            ShowCheckWords { sentence: claim.sentence.clone(), note }
            if claim.needs_link {
                input { class: "{FIELD} placeholder:text-muted-foreground", r#type: "text", inputmode: "url", autocapitalize: "none", aria_label: "Link to the proof", placeholder: "https://", value: "{link}", oninput: move |event| link.set(event.value()) }
            }
            button { r#type: "submit", class: MAIN, disabled: is_busy, "{label}" }
            button { r#type: "button", class: LINE, disabled: is_busy, onclick: edit, "Change the words" }
            button { r#type: "button", class: LINE, disabled: is_busy, onclick: remove, "Remove the sentence" }
        }
    }
}

#[component]
fn ShowCheckWords(sentence: String, note: &'static str) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            h2 { class: "text-base font-semibold leading-6 text-warning", "Is this true for your shop?" }
            p { class: "break-words text-base font-semibold leading-6 text-foreground", "{sentence}" }
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{note}" }
        }
    }
}
