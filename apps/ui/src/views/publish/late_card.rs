use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::route::Route;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::ShowPostPicture;
use crate::views::publish::late_words::format_late_title;
use crate::views::publish::late_words::format_old_days;
use crate::views::publish::late_words::format_plan_again;
use crate::views::publish::late_words::LATE_DETAIL;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::post_loader::SECOND;
use crate::views::publish::time_sheet::ShowTimeSheet;

const MAX_PICTURES: usize = 4;

#[component]
pub fn ShowLateCard(posts: Vec<Post>, #[props(default)] has_title: bool) -> Element {
    let count = posts.len();
    let days = format_old_days(&posts);
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg bg-muted p-4", aria_label: "{format_late_title(count)}",
            if has_title {
                div { class: "flex flex-col gap-1",
                    h2 { class: "text-lg font-bold leading-[1.625rem] text-foreground", "{format_late_title(count)}" }
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{LATE_DETAIL}" }
                }
            }
            div { class: "flex gap-2",
                for post in posts.into_iter().take(MAX_PICTURES) {
                    ShowPostPicture { key: "{post.id}", image: post.product.image_source(), class: "size-16" }
                }
            }
            p { class: "text-base leading-6 text-foreground/80", "{days}" }
            div { class: "flex flex-col gap-1",
                Link { to: Route::LateDays {}, class: MAIN, "{format_plan_again(count)}" }
                Link { to: Route::LateList {}, class: "{TEXT_LINK} text-foreground", "Look at each one" }
            }
        }
    }
}

#[component]
pub fn ShowMoveButton(post: Post, on_change: EventHandler<()>) -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        div { class: "min-w-24 flex-1",
            button { r#type: "button", class: SECOND, onclick: move |_| is_open.set(true), "Move" }
            if is_open() {
                ShowTimeSheet { post, on_change: move |_| on_change.call(()), on_close: move |()| is_open.set(false) }
            }
        }
    }
}
