use dioxus::prelude::*;

use crate::api::blog_calls::start_delivery;
use crate::api::client::fetch_json;
use crate::api::post_types::Post;
use crate::browser::wait_for_millis;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::publish::post_loader::ShowPostTitle;

const LOOK_MILLIS: u32 = 4_000;

#[component]
pub fn ShowSendState(post: Post, on_change: EventHandler<Post>) -> Element {
    let path = format!("/posts/{}", post.id);
    use_future(move || {
        let path = path.clone();
        async move {
            loop {
                wait_for_millis(LOOK_MILLIS).await;
                if let Ok(post) = fetch_json::<Post>(&path).await {
                    on_change.call(post);
                }
            }
        }
    });
    rsx! {
        div { class: "flex flex-col gap-2",
            ShowPostTitle { title: "kilat posts it to WordPress now" }
            p { role: "status", class: "text-base leading-6 text-muted-foreground", "You can close this page. It goes out by itself" }
        }
        Link { to: Route::Publish {}, class: TEXT_LINK, "See my week" }
    }
}

#[component]
pub fn ShowSendNow(id: String, on_change: EventHandler<Post>) -> Element {
    let attempt = use_attempt();
    let start = move |_| {
        let id = id.clone();
        attempt.start(async move {
            on_change.call(start_delivery(&id).await?);
            Ok(())
        });
    };
    rsx! {
        ShowProblemBox { attempt }
        button { r#type: "button", class: TEXT_LINK, disabled: attempt.is_running(), onclick: start, "Post it now" }
    }
}
