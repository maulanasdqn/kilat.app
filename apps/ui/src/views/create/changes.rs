use dioxus::prelude::*;

use crate::api::post_calls::restore_words;
use crate::api::post_calls::start_change;
use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::Attempt;
use crate::views::create::change_news::find_change_button;
use crate::views::create::change_news::ShowChangeNews;
use crate::views::create::change_news::MORE;
use crate::views::create::post_wish::save_sent_wish;
use crate::views::create::post_wish::ShowWishForm;

const CHIP: &str =
    "h-11 cursor-pointer rounded-full border border-foreground/40 px-4 text-[0.9375rem] \
    font-semibold text-foreground hover:bg-muted disabled:cursor-not-allowed disabled:opacity-60";
const ROW: &str = "min-h-14 w-full cursor-pointer border-b border-border text-left text-base \
    font-semibold text-foreground hover:bg-muted disabled:cursor-not-allowed disabled:opacity-60";

const CHANGES_USED: &str =
    "kilat changed this post many times. Tap the words to change them yourself";
const ALL_ROWS: [(&str, PostChange); 3] = [
    ("Shorter", PostChange::Shorter),
    ("New first line", PostChange::FirstLine),
    ("Longer", PostChange::Longer),
];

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

pub fn has_older_words(post: &Post) -> bool {
    let before = post.before.as_ref();
    before.is_some_and(|old| old.words != post.words)
}

#[component]
pub fn ShowChangeChips(post: Post, attempt: Attempt, on_change: EventHandler<Post>) -> Element {
    let mut is_open = use_signal(|| false);
    let mut sent = use_signal(|| None);
    let has_before = has_older_words(&post);
    let is_busy = post.state == PostState::Writing || attempt.is_running();
    let is_used = post.changes_left == 0;
    let (change_id, before_id) = (post.id.clone(), post.id.clone());
    let on_choice = use_callback(move |wanted: (PostChange, Option<String>)| {
        is_open.set(false);
        sent.set(Some(wanted.0));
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
    rsx! {
        div { class: "relative flex flex-wrap items-center gap-2",
            ShowChangeNews { post: post.clone(), sent }
            for (label, change) in ALL_ROWS.into_iter().take(2) {
                button { key: "{label}", id: find_change_button(change), r#type: "button", class: CHIP, disabled: is_busy || is_used,
                    onclick: move |_| on_choice.call((change, None)),
                    "{label}"
                }
            }
            button { id: MORE, r#type: "button", class: CHIP, disabled: is_busy, onclick: move |_| is_open.set(true), "More…" }
            if is_used {
                p { class: "w-full text-[0.9375rem] leading-6 text-muted-foreground", "{CHANGES_USED}" }
            }
        }
        if is_open() {
            ShowMoreChanges { id: post.id.clone(), has_before, is_used, on_choice, on_restore, on_close: move |()| is_open.set(false) }
        }
    }
}

#[component]
pub fn ShowMoreChanges(
    id: String,
    has_before: bool,
    is_used: bool,
    #[props(default)] has_all: bool,
    on_choice: EventHandler<(PostChange, Option<String>)>,
    on_restore: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let rows: &[(&str, PostChange)] = if has_all { &ALL_ROWS } else { &ALL_ROWS[2..] };
    rsx! {
        ShowSheet { label: "Change the post", on_close,
            ShowSheetHead { title: "Change the post", on_close }
            div {
                for &(label, change) in rows {
                    button { key: "{label}", r#type: "button", class: ROW, disabled: is_used, onclick: move |_| on_choice.call((change, None)), "{label}" }
                }
                if has_before {
                    button { r#type: "button", class: ROW, onclick: move |_| on_restore.call(()), "Go back to the words before" }
                }
            }
            if is_used {
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{CHANGES_USED}" }
            } else {
                ShowWishForm { id, on_choice }
            }
        }
    }
}
