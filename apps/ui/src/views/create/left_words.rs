use dioxus::prelude::*;

use crate::api::left_words::accept_left_words;
use crate::api::left_words::load_left_words;
use crate::api::left_words::LeftWords;
use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::browser::move_to_title;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::changes::start_post_change;
use crate::views::create::left_line::build_article_text;
use crate::views::create::left_line::build_left_text;
use crate::views::create::left_line::build_picture_text;
use crate::views::create::left_line::LeftText;

const AGAIN: &str = "h-14 w-full cursor-pointer rounded-lg border border-foreground/40 text-base \
    font-semibold text-foreground hover:bg-background disabled:cursor-not-allowed disabled:opacity-60";
const ACCEPT: &str = "min-h-11 w-fit cursor-pointer text-left text-base font-semibold \
    text-foreground hover:underline disabled:cursor-not-allowed disabled:opacity-60";

pub fn use_left_words(post: &Post) -> LeftWords {
    let is_open = post.state == PostState::Ready && post.used_at.is_none() && post.moved.is_none();
    let wanted = is_open.then(|| {
        let cards = post.find_carousel().map(|found| found.cards.clone());
        let words = (post.words.clone(), post.kept_words.clone());
        (post.id.clone(), words, cards)
    });
    let found = use_resource(use_reactive!(|wanted| async move {
        let (id, ..) = wanted?;
        load_left_words(&id).await.ok()
    }));
    let left = found().flatten().filter(|_| is_open);
    left.unwrap_or_default()
}

#[component]
fn ShowLeftCard(
    id: String,
    text: LeftText,
    words: Vec<String>,
    attempt: Attempt,
    on_main: EventHandler<()>,
    on_change: EventHandler<Post>,
) -> Element {
    let accept = move |_| {
        let (id, words) = (id.clone(), words.clone());
        attempt.start(async move {
            on_change.call(accept_left_words(&id, &words).await?);
            move_to_title();
            Ok(())
        });
    };
    let is_busy = attempt.is_running();
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg bg-muted p-4",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-lg font-semibold leading-6 text-foreground [overflow-wrap:anywhere]", "{text.title}" }
                p { class: "text-base leading-6 text-muted-foreground", "{text.detail}" }
            }
            button { r#type: "button", class: AGAIN, disabled: is_busy, onclick: move |_| on_main.call(()), "{text.action}" }
            button { r#type: "button", class: ACCEPT, disabled: is_busy, onclick: accept, "Keep it in this post" }
            ShowProblemBox { attempt }
        }
    }
}

#[component]
pub fn ShowLeftWords(id: String, left: LeftWords, on_change: EventHandler<Post>) -> Element {
    let attempt = use_attempt();
    let line_id = id.clone();
    let on_line = use_callback(move |post: Post| {
        on_change.call(post);
        move_to_title();
    });
    let on_main =
        move |()| start_post_change((attempt, on_line), &line_id, (PostChange::Line, None));
    rsx! {
        div { role: "status", class: "empty:hidden",
            if let Some(text) = build_left_text(&left) {
                ShowLeftCard { id, text, words: left.words, attempt, on_main, on_change }
            }
        }
    }
}

#[component]
pub fn ShowLeftPicture(
    id: String,
    left: LeftWords,
    on_open: EventHandler<usize>,
    on_change: EventHandler<Post>,
) -> Element {
    let attempt = use_attempt();
    let found = left.pictures.into_iter().next();
    let shown = found.and_then(|left| Some((build_picture_text(&left)?, left)));
    rsx! {
        div { role: "status", class: "empty:hidden",
            if let Some((text, left)) = shown {
                ShowLeftCard { id, text, words: left.words, attempt, on_main: move |()| on_open.call(left.place), on_change }
            }
        }
    }
}

#[component]
pub fn ShowLeftPart(
    id: String,
    left: LeftWords,
    on_open: EventHandler<String>,
    on_change: EventHandler<Post>,
) -> Element {
    let attempt = use_attempt();
    let first = left.words.first().cloned().unwrap_or_default();
    rsx! {
        div { role: "status", class: "empty:hidden",
            if let Some(text) = build_article_text(&left) {
                ShowLeftCard { id, text, words: left.words, attempt, on_main: move |()| on_open.call(first.clone()), on_change }
            }
        }
    }
}
