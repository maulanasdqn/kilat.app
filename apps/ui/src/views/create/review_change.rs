use dioxus::prelude::*;

use crate::api::post_calls::restore_words;
use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::views::account::attempt::Attempt;
use crate::views::create::changes::has_older_words;
use crate::views::create::changes::start_post_change;
use crate::views::create::changes::ShowMoreChanges;

#[component]
pub fn ShowReviewChange(
    post: Post,
    attempt: Attempt,
    class: &'static str,
    on_change: EventHandler<Post>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let is_busy = post.state == PostState::Writing || attempt.is_running();
    let (change_id, before_id) = (post.id.clone(), post.id.clone());
    let on_choice = move |wanted: (PostChange, Option<String>)| {
        is_open.set(false);
        start_post_change((attempt, on_change), &change_id, wanted);
    };
    let on_restore = move |()| {
        let id = before_id.clone();
        is_open.set(false);
        attempt.start(async move {
            on_change.call(restore_words(&id).await?);
            Ok(())
        });
    };
    rsx! {
        button { r#type: "button", class, disabled: is_busy, onclick: move |_| is_open.set(true), "Ask for a change" }
        if is_open() {
            ShowMoreChanges {
                id: post.id.clone(),
                has_before: has_older_words(&post),
                is_used: post.changes_left == 0,
                has_all: true,
                on_choice,
                on_restore,
                on_close: move |()| is_open.set(false),
            }
        }
    }
}
