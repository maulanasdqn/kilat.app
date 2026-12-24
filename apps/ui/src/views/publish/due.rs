use dioxus::prelude::*;

use crate::api::plan_calls::load_plan_week;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::route::Route;
use crate::views::create::ShowPostPicture;
use crate::views::publish::plan_words::find_plan_problem;
use crate::views::publish::plan_words::format_plan_line;
use crate::views::publish::plan_words::format_problem_title;
use crate::views::publish::plan_words::list_urgent_posts;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::ready::ShowReadyLine;

#[component]
pub fn ShowHomePosts() -> Element {
    let week = use_api(|| load_plan_week(0));
    let (posts, ready) = match &*week.read() {
        Some(Ok(week)) => (list_urgent_posts(week), week.ready.len()),
        _ => (Vec::new(), 0),
    };
    if posts.is_empty() && ready == 0 {
        return rsx! {};
    }
    rsx! {
        section { class: "mt-4 flex flex-col gap-3", aria_label: "Your posts",
            for post in posts {
                ShowUrgentPost { key: "{post.id}", post }
            }
            ShowReadyLine { count: ready }
        }
    }
}

#[component]
pub fn ShowUrgentPost(post: Post) -> Element {
    let id = post.id.clone();
    let problem = find_plan_problem(&post);
    let (to, label) = match problem.clone() {
        Some(label) => (Route::PostPage { id }, label),
        None => (
            Route::PhonePost { id },
            "Post it from this phone".to_string(),
        ),
    };
    let title = if problem.is_some() {
        format_problem_title(&post)
    } else {
        format_plan_line(&post).unwrap_or_default()
    };
    let look = if problem.is_some() {
        "text-warning"
    } else {
        "text-foreground"
    };
    rsx! {
        div { class: "flex flex-col gap-4 rounded-lg bg-muted p-4",
            div { class: "flex items-center gap-4",
                ShowPostPicture { image: post.product.image_source(), class: "size-18" }
                div { class: "min-w-0 flex-1",
                    p { class: "text-lg font-bold leading-[1.625rem] {look}", "{title}" }
                    p { class: "line-clamp-2 break-words text-base leading-6 text-muted-foreground", "{post.words.first_line}" }
                }
            }
            Link { to, class: MAIN, "{label}" }
        }
    }
}
