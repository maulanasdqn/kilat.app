use dioxus::prelude::*;

use crate::api::post_calls::read_post_price;
use crate::api::post_types::Post;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::post_words::format_post_title;
use crate::views::create::price_read::find_late_price;
use crate::views::publish::find_problem_page;

pub const ROW_ACTION: &str = "inline-flex min-h-11 cursor-pointer items-center text-[0.9375rem] \
    font-semibold text-foreground hover:underline disabled:opacity-60";

#[component]
pub fn ShowPostAgain(post: Post) -> Element {
    let attempt = use_attempt();
    let pages = use_navigator();
    let title = format_post_title(&post);
    let start = move |_| {
        let post = post.clone();
        attempt.start(async move {
            let is_old = post.is_price_old || find_late_price(&post).is_some();
            let post = if is_old {
                read_post_price(&post.id).await?
            } else {
                post
            };
            let to = match (post.has_video_claim(), post.claims.is_empty()) {
                (true, _) => find_problem_page(&post),
                (false, true) => Route::Places { id: post.id },
                (false, false) => Route::AgainCheck { id: post.id },
            };
            pages.push(to);
            Ok(())
        });
    };
    let label = if attempt.is_running() {
        "kilat reads your price…"
    } else {
        "Post it again"
    };
    rsx! {
        button { r#type: "button", class: ROW_ACTION, aria_label: "{label}: {title}", disabled: attempt.is_running(), onclick: start, "{label}" }
        ShowProblemBox { attempt }
    }
}
