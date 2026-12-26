use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::route::Route;
use crate::views::create::format_post_title;
use crate::views::create::ShowPostPicture;
use crate::views::publish::ShowTimeSheet;
use crate::views::publish::MAIN;
use crate::views::yes::words::format_asked_title;
use crate::views::yes::words::format_place_time;

#[component]
pub fn ShowAskedLine(count: usize) -> Element {
    if count == 0 {
        return rsx! {};
    }
    let title = format_asked_title(count);
    let label = if count == 1 { "Read it" } else { "Read them" };
    rsx! {
        div { class: "flex min-h-14 items-center justify-between gap-4 rounded-lg bg-muted px-4",
            p { class: "text-base leading-6 text-foreground", "{title}" }
            Link { to: Route::AskedPosts {}, class: "inline-flex min-h-11 shrink-0 items-center text-base font-semibold text-foreground hover:underline", aria_label: "{label}. {title}", "{label}" }
        }
    }
}

#[component]
pub fn ShowMissedPost(
    post: Post,
    on_change: EventHandler<Post>,
    #[props(default)] has_title: bool,
) -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        div { class: "flex flex-col gap-4 rounded-lg bg-muted p-4",
            div { class: "flex items-center gap-4",
                ShowPostPicture { image: post.product.image_source(), class: "size-18" }
                div { class: "min-w-0 flex-1",
                    if has_title {
                        p { class: "text-lg font-bold leading-[1.625rem] text-foreground", "This post got no yes in time" }
                    }
                    p { class: "line-clamp-2 break-words text-base leading-6 text-foreground/80", "{format_post_title(&post)}" }
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{format_place_time(&post)}" }
                }
            }
            button { r#type: "button", class: MAIN, onclick: move |_| is_open.set(true), "Choose a new day" }
        }
        if is_open() {
            ShowTimeSheet { post, on_change, on_close: move |()| is_open.set(false) }
        }
    }
}
