use dioxus::prelude::*;

use crate::api::post_calls::delete_post;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;

const HALF: &str = "h-13 flex-1 cursor-pointer rounded-lg border border-foreground/40 text-base \
    font-semibold text-foreground hover:bg-muted disabled:opacity-60";

async fn show_question(event: MountedEvent) {
    let options = ScrollToOptions {
        behavior: ScrollBehavior::Smooth,
        vertical: ScrollLogicalPosition::Center,
        horizontal: ScrollLogicalPosition::Nearest,
    };
    let _ = event.scroll_to_with_options(options).await;
}

#[component]
pub fn ShowDeletePost(id: String, on_delete: Option<EventHandler<()>>) -> Element {
    let attempt = use_attempt();
    let pages = use_navigator();
    let mut is_sure = use_signal(|| false);
    let from = format!("/create/posts/{id}");
    let start = move |_| {
        let id = id.clone();
        attempt.start(async move {
            delete_post(&id).await?;
            if let Some(on_delete) = on_delete {
                on_delete.call(());
            } else {
                pages.replace(Route::Create {});
            }
            Ok(())
        });
    };
    if !is_sure() {
        return rsx! {
            button { r#type: "button", class: "{TEXT_LINK} text-muted-foreground", onclick: move |_| is_sure.set(true), "Delete this post" }
            Link { to: Route::Help { from }, class: "{TEXT_LINK} text-muted-foreground lg:hidden", "Get help" }
        };
    }
    rsx! {
        div { class: "flex flex-col gap-3 rounded-lg bg-muted p-5", onmounted: show_question,
            p { role: "alert", class: "text-base leading-6 text-foreground", "Delete this post? You cannot bring it back" }
            ShowProblemBox { attempt }
            div { class: "flex gap-3",
                button { r#type: "button", class: HALF, disabled: attempt.is_running(), onclick: start, "Delete" }
                button { r#type: "button", class: HALF, onclick: move |_| is_sure.set(false), "Cancel" }
            }
        }
    }
}
