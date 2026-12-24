use dioxus::prelude::*;

use crate::api::post_calls::restore_words;
use crate::api::post_calls::start_change;
use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::attempt::Attempt;
use crate::views::account::fields::FIELD;

const CHIP: &str = "h-11 cursor-pointer rounded-full border border-foreground/40 px-4 text-[15px] \
    font-semibold text-foreground hover:bg-muted disabled:cursor-not-allowed disabled:opacity-60";
const ROW: &str = "min-h-14 w-full cursor-pointer border-b border-border text-left text-base \
    font-semibold text-foreground hover:bg-muted disabled:cursor-not-allowed disabled:opacity-60";

pub fn start_post_change(
    (attempt, on_change): (Attempt, EventHandler<Post>),
    id: &str,
    wanted: (PostChange, Option<String>),
) {
    let id = id.to_string();
    attempt.start(async move {
        on_change.call(start_change(&id, wanted).await?);
        Ok(())
    });
}

#[component]
pub fn ShowChangeChips(post: Post, attempt: Attempt, on_change: EventHandler<Post>) -> Element {
    let mut is_open = use_signal(|| false);
    let is_busy = post.state == PostState::Writing || attempt.is_running();
    let is_used = post.changes_left == 0;
    let (change_id, before_id) = (post.id.clone(), post.id.clone());
    let on_choice = use_callback(move |wanted: (PostChange, Option<String>)| {
        is_open.set(false);
        start_post_change((attempt, on_change), &change_id, wanted);
    });
    let on_restore = use_callback(move |()| {
        let id = before_id.clone();
        is_open.set(false);
        attempt.start(async move {
            on_change.call(restore_words(&id).await?);
            Ok(())
        });
    });
    let chips = [
        ("Shorter", PostChange::Shorter),
        ("New first line", PostChange::FirstLine),
    ];
    rsx! {
        div { class: "flex flex-wrap items-center gap-2",
            for (label, change) in chips {
                button { key: "{label}", r#type: "button", class: CHIP, disabled: is_busy || is_used,
                    onclick: move |_| on_choice.call((change, None)),
                    "{label}"
                }
            }
            button { r#type: "button", class: CHIP, disabled: is_busy, onclick: move |_| is_open.set(true), "More…" }
            if is_used {
                p { class: "w-full text-[15px] leading-6 text-muted-foreground", "kilat changed this post many times. Tap the words to change them yourself" }
            }
        }
        if is_open() {
            ShowMoreChanges { has_before: post.before.is_some(), is_used, on_choice, on_restore, on_close: move |()| is_open.set(false) }
        }
    }
}

#[component]
fn ShowMoreChanges(
    has_before: bool,
    is_used: bool,
    on_choice: EventHandler<(PostChange, Option<String>)>,
    on_restore: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "fixed inset-0 z-50 m-0 flex items-end justify-center bg-black/60 sm:items-center", onclick: move |_| on_close.call(()),
            div { class: "flex max-h-[80dvh] w-full flex-col gap-3 overflow-y-auto rounded-t-2xl bg-background px-5 pb-6 pt-4 sm:max-w-md sm:rounded-2xl sm:border sm:border-border", role: "dialog", aria_label: "Change the post", aria_modal: true,
                onclick: move |event| event.stop_propagation(),
                div { class: "flex items-center justify-between gap-3",
                    h2 { class: "text-xl font-bold text-foreground", "Change the post" }
                    button { r#type: "button", class: "grid size-11 shrink-0 cursor-pointer place-items-center text-muted-foreground hover:text-foreground", aria_label: "Close", onclick: move |_| on_close.call(()), ShowIcon { name: IconName::X } }
                }
                div {
                    button { r#type: "button", class: ROW, disabled: is_used, onclick: move |_| on_choice.call((PostChange::Longer, None)), "Longer" }
                    if has_before {
                        button { r#type: "button", class: ROW, onclick: move |_| on_restore.call(()), "Go back to the words before" }
                    }
                }
                if !is_used {
                    ShowWishForm { on_choice }
                }
            }
        }
    }
}

#[component]
fn ShowWishForm(on_choice: EventHandler<(PostChange, Option<String>)>) -> Element {
    let mut wish = use_signal(String::new);
    let send = move |event: FormEvent| {
        event.prevent_default();
        let text = wish().trim().to_string();
        if !text.is_empty() {
            on_choice.call((PostChange::Wish, Some(text)));
        }
    };
    rsx! {
        form { class: "flex flex-col gap-3", onsubmit: send,
            div { class: "space-y-2",
                label { r#for: "wish", class: "block text-sm font-semibold text-foreground", "Say what to change" }
                input { id: "wish", class: FIELD, r#type: "text", maxlength: 300, value: "{wish}", oninput: move |event| wish.set(event.value()) }
            }
            button { r#type: "submit", class: "h-[52px] shrink-0 cursor-pointer rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85", "Change it" }
        }
    }
}
