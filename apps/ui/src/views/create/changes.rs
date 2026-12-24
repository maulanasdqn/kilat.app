use dioxus::prelude::*;

use crate::api::post_calls::restore_words;
use crate::api::post_calls::start_change;
use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::Attempt;
use crate::views::create::post_wish::save_sent_wish;
use crate::views::create::post_wish::ShowWishForm;

const CHIP: &str =
    "h-11 cursor-pointer rounded-full border border-foreground/40 px-4 text-[0.9375rem] \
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
        let wish = wanted.1.clone();
        let post = start_change(&id, wanted).await?;
        save_sent_wish(&id, wish);
        on_change.call(post);
        Ok(())
    });
}

#[component]
pub fn ShowChangeChips(post: Post, attempt: Attempt, on_change: EventHandler<Post>) -> Element {
    let mut is_open = use_signal(|| false);
    let has_before = post
        .before
        .as_ref()
        .is_some_and(|old| old.words != post.words);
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
                p { class: "w-full text-[0.9375rem] leading-6 text-muted-foreground", "kilat changed this post many times. Tap the words to change them yourself" }
            }
        }
        if is_open() {
            ShowMoreChanges { id: post.id.clone(), has_before, is_used, on_choice, on_restore, on_close: move |()| is_open.set(false) }
        }
    }
}

#[component]
fn ShowMoreChanges(
    id: String,
    has_before: bool,
    is_used: bool,
    on_choice: EventHandler<(PostChange, Option<String>)>,
    on_restore: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    rsx! {
        ShowSheet { label: "Change the post", on_close,
            ShowSheetHead { title: "Change the post", on_close }
            div {
                button { r#type: "button", class: ROW, disabled: is_used, onclick: move |_| on_choice.call((PostChange::Longer, None)), "Longer" }
                if has_before {
                    button { r#type: "button", class: ROW, onclick: move |_| on_restore.call(()), "Go back to the words before" }
                }
            }
            if !is_used {
                ShowWishForm { id, on_choice }
            }
        }
    }
}
