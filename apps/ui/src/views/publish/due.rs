use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::route::Route;
use crate::views::create::format_post_title;
use crate::views::create::ShowPostPicture;
use crate::views::publish::device_words::ShowDeviceWords;
use crate::views::publish::late_card::ShowMoveButton;
use crate::views::publish::late_words::format_old_days;
use crate::views::publish::plan_words::find_plan_problem;
use crate::views::publish::plan_words::find_problem_page;
use crate::views::publish::plan_words::format_plan_line;
use crate::views::publish::plan_words::format_problem_title;
use crate::views::publish::post_loader::MAIN;

#[component]
pub fn ShowUrgentPost(post: Post, #[props(default)] on_change: EventHandler<()>) -> Element {
    let id = post.id.clone();
    let problem = find_plan_problem(&post);
    let (to, label) = match problem.clone() {
        Some(label) => (find_problem_page(&post), label),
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
                    p { class: "line-clamp-2 break-words text-base leading-6 text-muted-foreground", "{format_post_title(&post)}" }
                    if post.send.is_late {
                        p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{format_old_days(std::slice::from_ref(&post))}" }
                    }
                }
            }
            div { class: "flex flex-wrap gap-3",
                Link { to, class: "{MAIN} min-w-48 flex-[3]", ShowDeviceWords { text: label } }
                if post.send.is_late && problem.is_none() {
                    ShowMoveButton { post, on_change }
                }
            }
        }
    }
}
