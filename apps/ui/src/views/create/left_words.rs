use dioxus::prelude::*;

use crate::api::post_calls::list_left_words;
use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::views::create::left_line::format_left_line;

#[component]
pub fn ShowLeftWords(post: Post) -> Element {
    let is_open = post.state == PostState::Ready && post.used_at.is_none() && post.moved.is_none();
    let wanted = is_open.then(|| (post.id.clone(), post.words.clone()));
    let found = use_resource(use_reactive!(|wanted| async move {
        let (id, _) = wanted?;
        list_left_words(&id).await.ok()
    }));
    let words = found().flatten().filter(|_| is_open);
    let line = words.and_then(|words| format_left_line(&words));
    rsx! {
        div { role: "status", class: "empty:hidden",
            if let Some(line) = line {
                p { class: "rounded-lg bg-muted p-4 text-base leading-6 text-foreground [overflow-wrap:anywhere]", "{line}" }
            }
        }
    }
}
