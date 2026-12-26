use dioxus::prelude::*;

use crate::api::post_types::PostRequest;
use crate::api::question_types::OwnLook;
use crate::api::session::use_session;
use crate::api::word_store::build_draft_key;
use crate::api::word_store::load_words;
use crate::api::word_store::save_words;
use crate::api::word_store::StoredDraft;
use crate::browser::move_to_field;
use crate::route::Route;
use crate::views::questions::ask_own::QuestionControls;
use crate::views::questions::ask_own::OWN_FIELD;
use crate::views::questions::hide_button::LIST_TITLE;

const MAIN: &str = "bg-primary text-primary-foreground hover:bg-primary/85";
const QUIET: &str = "bg-muted text-foreground hover:bg-muted/70";

async fn save_idea(text: String) {
    let request = PostRequest::default();
    let key = build_draft_key(&request);
    let old = load_words::<StoredDraft>(&key).await;
    let mut draft = old.unwrap_or(StoredDraft {
        request,
        post_id: None,
    });
    let idea = draft.request.idea.take().unwrap_or_default();
    draft.request.idea = Some(if idea.trim().is_empty() || idea.contains(&text) {
        text
    } else {
        format!("{idea}\n\n{text}")
    });
    save_words(&key, &draft);
}

#[component]
pub fn ShowNoAnswer(look: OwnLook, credits: Option<i64>, controls: QuestionControls) -> Element {
    let (title, detail) = look.format_empty(credits);
    let can_write = use_session().can_write();
    let pages = navigator();
    let mut text = controls.text;
    let own_text = look.text.clone();
    let change = move |()| {
        text.set(own_text.clone());
        move_to_field(OWN_FIELD);
    };
    let write = move |()| {
        let text = look.text.clone();
        spawn(async move {
            save_idea(text).await;
            pages.push(Route::Create {});
        });
    };
    rsx! {
        div { role: "status", class: "flex flex-col gap-1 py-2",
            h2 { id: LIST_TITLE, tabindex: "-1", class: "text-lg font-bold leading-7 text-foreground outline-none [overflow-wrap:anywhere]", "{title}" }
            p { class: "text-base leading-6 text-muted-foreground", "{detail}" }
        }
        div { class: "flex flex-col gap-3",
            ShowNextStep { title: "Ask it in another way", detail: "Your question is in the field, ready to change", look: MAIN, on_start: change }
            if can_write {
                ShowNextStep { title: "Write about it anyway", detail: "From what you know. The post starts with your question", look: QUIET, on_start: write }
            }
        }
    }
}

#[component]
fn ShowNextStep(
    title: &'static str,
    detail: &'static str,
    look: &'static str,
    on_start: EventHandler<()>,
) -> Element {
    rsx! {
        button { r#type: "button", class: "motion-press flex w-full cursor-pointer flex-col items-start gap-1 rounded-lg p-5 text-left {look}", onclick: move |_| on_start.call(()),
            span { class: "text-lg font-bold leading-6", "{title}" }
            span { class: "text-[0.9375rem] leading-6 opacity-80", "{detail}" }
        }
    }
}
