use dioxus::prelude::*;

use crate::api::plan_calls::save_posted_day;
use crate::api::plan_types::PostedDay;
use crate::api::post_types::Post;
use crate::browser::move_to_title;
use crate::browser::scroll_main_to_top;
use crate::browser::wait_for_millis;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::publish::round_words::list_hand_turns;

const SHUT_MILLIS: u32 = 1_000;

pub fn use_turn_change(
    count: usize,
    on_change: EventHandler<Post>,
) -> (Signal<bool>, EventHandler<Post>) {
    let mut is_shut = use_signal(|| false);
    let on_turn = use_callback(move |changed: Post| {
        let is_next = changed.round.len() != count;
        on_change.call(changed);
        if is_next {
            is_shut.set(true);
            scroll_main_to_top();
            move_to_title();
            spawn(async move {
                wait_for_millis(SHUT_MILLIS).await;
                is_shut.set(false);
            });
        }
    });
    (is_shut, on_turn)
}

#[component]
pub fn ShowDoneLine(post: Post, on_change: EventHandler<Post>) -> Element {
    let attempt = use_attempt();
    let Some(turn) = list_hand_turns(&post).last().copied().cloned() else {
        return rsx! {};
    };
    let name = turn.place.get_name();
    let id = post.id.clone();
    let undo = move |_| {
        let (id, turn) = (id.clone(), turn.clone());
        attempt.start(async move {
            let row = (turn.place, turn.posted_at.as_str());
            on_change.call(save_posted_day(&id, row, &PostedDay::NotYet).await?);
            Ok(())
        });
    };
    rsx! {
        div { class: "flex items-center justify-between gap-4 rounded-lg bg-muted px-4 py-2",
            p { role: "status", class: "min-w-0 text-base leading-6 text-foreground", "{name} is done" }
            button { r#type: "button", class: "min-h-11 cursor-pointer text-base font-semibold text-foreground underline underline-offset-4 disabled:opacity-60", disabled: attempt.is_running(), onclick: undo, "Undo" }
        }
        ShowProblemBox { attempt }
    }
}
