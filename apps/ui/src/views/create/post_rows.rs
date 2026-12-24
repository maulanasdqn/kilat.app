use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::route::Route;
use crate::views::create::post_words::format_post_state;
use crate::views::create::post_words::format_post_title;
use crate::views::create::product::ShowPostPicture;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;

#[component]
pub fn ShowPostRows() -> Element {
    let posts = use_api(|| async { fetch_json::<Vec<Post>>("/posts").await });
    rsx! {
        match &*posts.read() {
            None => rsx! { ShowLoadingRows {} },
            Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
            Some(Ok(rows)) if rows.is_empty() => rsx! {},
            Some(Ok(rows)) => rsx! {
                section { class: "flex flex-col gap-3",
                    h2 { class: "text-xl font-bold text-foreground", "Your posts" }
                    for post in rows.clone() {
                        ShowPostRow { key: "{post.id}", post }
                    }
                }
            },
        }
    }
}

#[component]
fn ShowPostRow(post: Post) -> Element {
    let look = if post.claims.is_empty() {
        "text-muted-foreground"
    } else {
        "font-semibold text-warning"
    };
    let to = Route::PostPage {
        id: post.id.clone(),
    };
    rsx! {
        Link { to, class: "flex items-center gap-4 rounded-lg bg-muted p-3 hover:bg-muted/70",
            ShowPostPicture { image: post.product.image_source(), class: "size-16" }
            div { class: "min-w-0 flex-1",
                p { class: "line-clamp-2 break-words text-base font-semibold leading-6 text-foreground", "{format_post_title(&post)}" }
                p { class: "text-[0.9375rem] leading-6 {look}", "{format_post_state(&post)}" }
            }
        }
    }
}
