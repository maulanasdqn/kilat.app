use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::browser::move_lost_focus;

pub const MORE: &str = "change-more";

pub fn format_change_news(change: PostChange) -> &'static str {
    match change {
        PostChange::Shorter => "Your post is shorter",
        PostChange::Longer => "Your post is longer",
        PostChange::FirstLine => "Your post has a new first line",
        _ => "Your post has new words",
    }
}

pub fn find_change_button(change: PostChange) -> &'static str {
    match change {
        PostChange::Shorter => "change-shorter",
        PostChange::FirstLine => "change-first-line",
        _ => MORE,
    }
}

#[component]
pub fn ShowChangeNews(post: Post, sent: Signal<Option<PostChange>>) -> Element {
    let mut news = use_signal(|| "");
    let mut had_change = use_signal(|| false);
    let is_writing = post.state == PostState::Writing;
    let has_problem = post.problem.is_some();
    use_effect(use_reactive!(|(is_writing, has_problem)| {
        let has_end = *had_change.peek() && !is_writing;
        had_change.set(is_writing);
        if is_writing {
            news.set("");
        }
        let Some(change) = sent.peek().filter(|_| has_end) else {
            return;
        };
        sent.set(None);
        if !has_problem {
            news.set(format_change_news(change));
        }
        move_lost_focus(find_change_button(change));
    }));
    rsx! {
        p { role: "status", class: "sr-only", "{news}" }
    }
}

#[cfg(test)]
#[path = "change_news_tests.rs"]
mod tests;
