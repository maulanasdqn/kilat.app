use dioxus::prelude::*;

use crate::api::left_words::LeftWords;
use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::views::create::ShowLeftWords;
use crate::views::create::ShowPostCard;

#[component]
pub fn ShowPictureWords(
    post: Post,
    left: LeftWords,
    is_waiting: bool,
    is_open: Signal<bool>,
    is_late: Signal<bool>,
    on_change: EventHandler<Post>,
) -> Element {
    let is_locked = post.state == PostState::Writing;
    let problem = post.problem.clone().filter(|_| !is_locked);
    rsx! {
        section { class: "flex flex-col gap-3",
            h2 { class: "text-xl font-bold leading-7 text-foreground", "Words under the pictures" }
            if is_locked {
                p { role: "status", class: "text-base leading-6 text-muted-foreground", "kilat changes the words…" }
            }
            if let Some(problem) = problem {
                p { role: "alert", class: "rounded-lg bg-muted p-4 text-base leading-6 text-foreground", "{problem}" }
            }
            if !is_waiting && !is_open() {
                ShowLeftWords { id: post.id.clone(), left: left.clone(), on_change }
            }
            ShowPostCard { post, marked: left.lines, has_picture: false, is_waiting, is_locked, is_open, is_late, on_change }
        }
    }
}
