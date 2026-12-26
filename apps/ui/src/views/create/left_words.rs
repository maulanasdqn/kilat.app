use dioxus::prelude::*;

use crate::api::left_words::accept_left_words;
use crate::api::left_words::load_left_words;
use crate::api::left_words::LeftWords;
use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::browser::move_to_title;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::changes::start_post_change;
use crate::views::create::left_line::build_left_text;

const AGAIN: &str = "h-14 w-full cursor-pointer rounded-lg border border-foreground/40 text-base \
    font-semibold text-foreground hover:bg-background disabled:cursor-not-allowed disabled:opacity-60";
const ACCEPT: &str = "min-h-11 w-fit cursor-pointer text-left text-base font-semibold \
    text-foreground hover:underline disabled:cursor-not-allowed disabled:opacity-60";

pub fn use_left_words(post: &Post) -> LeftWords {
    let is_open = post.state == PostState::Ready && post.used_at.is_none() && post.moved.is_none();
    let wanted = is_open.then(|| {
        let (words, accepted) = (post.words.clone(), post.kept_words.clone());
        (post.id.clone(), words, accepted)
    });
    let found = use_resource(use_reactive!(|wanted| async move {
        let (id, ..) = wanted?;
        load_left_words(&id).await.ok()
    }));
    let left = found().flatten().filter(|_| is_open);
    left.unwrap_or_default()
}

#[component]
pub fn ShowLeftWords(id: String, left: LeftWords, on_change: EventHandler<Post>) -> Element {
    let attempt = use_attempt();
    let on_change = use_callback(move |post: Post| {
        on_change.call(post);
        move_to_title();
    });
    let line_id = id.clone();
    let write = move |_| {
        start_post_change((attempt, on_change), &line_id, (PostChange::Line, None));
    };
    let accept = move |_| {
        let id = id.clone();
        attempt.start(async move {
            on_change.call(accept_left_words(&id).await?);
            Ok(())
        });
    };
    let is_busy = attempt.is_running();
    rsx! {
        div { role: "status", class: "empty:hidden",
            if let Some(text) = build_left_text(&left) {
                section { class: "flex flex-col gap-4 rounded-lg bg-muted p-4",
                    div { class: "flex flex-col gap-1",
                        h2 { class: "text-lg font-semibold leading-6 text-foreground [overflow-wrap:anywhere]", "{text.title}" }
                        p { class: "text-base leading-6 text-muted-foreground", "{text.detail}" }
                    }
                    button { r#type: "button", class: AGAIN, disabled: is_busy, onclick: write, "{text.action}" }
                    button { r#type: "button", class: ACCEPT, disabled: is_busy, onclick: accept, "Keep it in this post" }
                    ShowProblemBox { attempt }
                }
            }
        }
    }
}
