use dioxus::prelude::*;

use crate::api::post_calls::save_post_words;
use crate::api::post_types::Post;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::start::AREA;

const LABEL: &str = "block text-sm font-semibold text-foreground";

#[component]
pub fn ShowPostCard(
    post: Post,
    is_locked: bool,
    is_open: Signal<bool>,
    on_change: EventHandler<Post>,
) -> Element {
    let words = post.words.clone();
    let save = move |changed: Post| {
        is_open.set(false);
        on_change.call(changed);
    };
    let look = if is_locked {
        "opacity-60"
    } else {
        "hover:bg-muted/70"
    };
    rsx! {
        div { class: "overflow-hidden rounded-lg bg-muted",
            if let Some(image) = post.product.image_source() {
                img { class: "max-h-[40dvh] w-full bg-background object-contain", src: "{image}", alt: "{post.product.title}", referrerpolicy: "no-referrer" }
            }
            if is_open() && !is_locked {
                ShowEditor { post, on_save: save, on_close: move |()| is_open.set(false) }
            } else {
                button { r#type: "button", class: "flex w-full cursor-pointer flex-col gap-3 p-5 text-left text-base leading-[26px] text-foreground {look}", disabled: is_locked, onclick: move |_| is_open.set(true),
                    span { class: "break-words text-lg font-bold leading-7", "{words.first_line}" }
                    span { class: "whitespace-pre-line break-words", "{words.text}" }
                    if !words.last_line.is_empty() {
                        span { class: "break-words font-bold", "{words.last_line}" }
                    }
                    span { class: "sr-only", "Change the words" }
                }
            }
        }
    }
}

#[component]
fn ShowEditor(post: Post, on_save: EventHandler<Post>, on_close: EventHandler<()>) -> Element {
    let attempt = use_attempt();
    let start_words = post.words.clone();
    let mut words = use_signal(move || start_words);
    let id = post.id.clone();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let id = id.clone();
        attempt.start(async move {
            let changed = save_post_words(&id, &words()).await?;
            on_save.call(changed);
            Ok(())
        });
    };
    rsx! {
        form { class: "flex flex-col gap-4 p-5", onsubmit: save,
            div { class: "space-y-2",
                label { r#for: "first-line", class: LABEL, "First line" }
                input { id: "first-line", class: FIELD, r#type: "text", maxlength: 200, value: "{words.read().first_line}", oninput: move |event| words.write().first_line = event.value() }
            }
            div { class: "space-y-2",
                label { r#for: "post-text", class: LABEL, "Text" }
                textarea { id: "post-text", class: "{AREA} min-h-40", maxlength: 1500, value: "{words.read().text}", oninput: move |event| words.write().text = event.value() }
            }
            div { class: "space-y-2",
                label { r#for: "last-line", class: LABEL, "Last line" }
                input { id: "last-line", class: FIELD, r#type: "text", maxlength: 200, value: "{words.read().last_line}", oninput: move |event| words.write().last_line = event.value() }
            }
            ShowProblemBox { attempt }
            ShowSubmitButton { label: "Save the words", is_running: attempt.is_running() }
            button { r#type: "button", class: TEXT_LINK, onclick: move |_| on_close.call(()), "Cancel" }
        }
    }
}
