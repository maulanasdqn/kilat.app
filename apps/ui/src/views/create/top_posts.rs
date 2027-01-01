use dioxus::prelude::*;

use crate::api::post_list_types::TopPost;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::create::list_words::format_top_line;
use crate::views::create::post_again::ShowPostAgain;
use crate::views::create::post_words::format_post_title;
use crate::views::create::product::ShowPostPicture;

const TITLE: &str = "Your best posts";

#[component]
pub fn ShowTopPosts(rows: Vec<TopPost>) -> Element {
    if rows.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "flex flex-col gap-5", aria_label: TITLE,
            h2 { class: "text-xl font-bold leading-7 text-foreground", "{TITLE}" }
            for row in rows {
                ShowTopPost { key: "{row.post.id}", row }
            }
        }
    }
}

#[component]
fn ShowTopPost(row: TopPost) -> Element {
    let is_waiting = use_session().is_brand_waiting();
    let line = format_top_line(&row.top);
    let post = row.post;
    let page = Route::PostPage {
        id: post.id.clone(),
    };
    rsx! {
        div { class: "flex items-start gap-4",
            ShowPostPicture { image: post.product.image_source(), class: "size-18" }
            div { class: "flex min-w-0 flex-1 flex-col items-start gap-0.5",
                Link { to: page, class: "line-clamp-2 break-words text-base font-semibold leading-6 text-foreground hover:underline", "{format_post_title(&post)}" }
                p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{line}" }
                if post.can_plan() && !is_waiting {
                    ShowPostAgain { post: post.clone() }
                }
            }
        }
    }
}
