use dioxus::prelude::*;

use crate::api::folder_calls::save_note;
use crate::api::folder_types::Bookmark;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;

const LINK: &str =
    "h-11 w-fit cursor-pointer px-1 text-[0.9375rem] font-semibold text-foreground hover:underline";

#[component]
pub fn ShowNoteText(note: String) -> Element {
    rsx! {
        p { class: "whitespace-pre-line break-words border-l-2 border-warning pl-3 text-[0.9375rem] leading-6 text-foreground", "{note}" }
    }
}

#[component]
pub fn ShowNote(item: Bookmark, children: Element) -> Element {
    let mut note = use_signal(|| item.note.clone().unwrap_or_default());
    let mut is_open = use_signal(|| false);
    if is_open() {
        return rsx! {
            ShowNoteForm { item, note: note(), on_save: move |text| { note.set(text); is_open.set(false); }, on_close: move |()| is_open.set(false) }
        };
    }
    rsx! {
        if !note().is_empty() {
            div { class: "px-1", ShowNoteText { note: note() } }
        }
        div { class: "flex justify-between gap-3",
            button { r#type: "button", class: LINK, onclick: move |_| is_open.set(true), if note().is_empty() { "Add a note" } else { "Change the note" } }
            {children}
        }
    }
}

#[component]
fn ShowNoteForm(
    item: Bookmark,
    note: String,
    on_save: EventHandler<String>,
    on_close: EventHandler<()>,
) -> Element {
    let toasts = use_toasts();
    let mut text = use_signal(|| note);
    let start = move |event: FormEvent| {
        event.prevent_default();
        let (folder_id, id) = (item.folder_id.clone(), item.id.clone());
        spawn(async move {
            match save_note(&folder_id, &id, text()).await {
                Ok(saved) => on_save.call(saved.note.unwrap_or_default()),
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
        });
    };
    rsx! {
        form { class: "flex flex-col gap-2 px-1", onsubmit: start,
            textarea { class: "min-h-24 w-full rounded-lg border border-foreground/40 bg-card px-4 py-3 text-base text-foreground outline-none focus:border-primary", aria_label: "Your note", maxlength: 500, value: "{text}", oninput: move |event| text.set(event.value()) }
            div { class: "flex gap-2",
                button { r#type: "submit", class: "h-12 cursor-pointer rounded-lg bg-primary px-5 text-base font-semibold text-primary-foreground hover:bg-primary/85", "Save the note" }
                button { r#type: "button", class: "h-12 cursor-pointer px-4 text-base font-semibold text-foreground hover:underline", onclick: move |_| on_close.call(()), "Cancel" }
            }
        }
    }
}
