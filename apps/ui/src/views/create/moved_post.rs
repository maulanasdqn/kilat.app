use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::delete::ShowDeletePost;
use crate::views::create::moved_parts::ShowCopyButton;
use crate::views::create::moved_parts::ShowMovedFiles;
use crate::views::create::moved_parts::ShowMovedWords;
use crate::views::create::next_step::find_next_page;
use crate::views::create::post_ready::MAIN;
use crate::views::create::post_words::format_post_state;
use crate::views::create::post_words::format_post_title;
use crate::views::publish::ACTIONS;

const NOTE: &str = "kilat cannot change this type of post yet";

#[component]
pub fn ShowMovedPost(post: Post) -> Element {
    let title = format_post_title(&post);
    let state = format_post_state(&post);
    let text = post.words.build_text();
    let can_plan = post.can_plan() || post.plan.is_some();
    let (to, label) = find_next_page(&post);
    rsx! {
        ShowBackLink { to: Route::Create {}, label: "Create" }
        div { class: "flex flex-col gap-1",
            h1 { class: "break-words text-2xl font-bold leading-8 tracking-tight text-foreground", "{title}" }
            p { class: "text-base leading-6 text-muted-foreground", "{state}" }
        }
        ShowMovedFiles { post: post.clone() }
        ShowMovedWords { post: post.clone() }
        p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{NOTE}" }
        ShowDeletePost { id: post.id.clone() }
        div { class: ACTIONS,
            if can_plan {
                Link { to, class: "{MAIN} grid place-items-center", "{label}" }
                ShowCopyButton { text, label: "Copy the words", class: TEXT_LINK }
            } else {
                ShowCopyButton { text, label: "Copy the words", class: MAIN }
            }
        }
    }
}
