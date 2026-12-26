use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::yes_calls::load_asked;
use crate::api::yes_calls::open_held_post;
use crate::ui::icon::IconName;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::publish::MAIN;
use crate::views::yes::words::format_open_title;
use crate::views::yes::words::format_place_time;
use crate::views::yes::words::LABEL;
use crate::views::yes::LINK;

#[component]
pub fn ShowOpenLink(post: Post, on_change: EventHandler<Post>) -> Element {
    let mut is_open = use_signal(|| false);
    if !use_session().is_owner() {
        return rsx! {};
    }
    rsx! {
        button { r#type: "button", class: LINK, onclick: move |_| is_open.set(true), "{LABEL}" }
        if is_open() {
            ShowOpenSheet { post, on_change, on_close: move |()| is_open.set(false) }
        }
    }
}

#[component]
fn ShowOpenSheet(post: Post, on_change: EventHandler<Post>, on_close: EventHandler<()>) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let asked = use_api(load_asked);
    let readers = match &*asked.read() {
        Some(Ok(found)) => found.list_readers(),
        _ => Vec::new(),
    };
    let id = post.id.clone();
    let start = move |_| {
        let id = id.clone();
        attempt.start(async move {
            let post = open_held_post(&id).await?;
            toasts.show(IconName::CircleCheck, "Your post is planned");
            on_close.call(());
            on_change.call(post);
            Ok(())
        });
    };
    rsx! {
        ShowSheet { label: LABEL, on_close,
            ShowSheetHead { title: format_open_title(&readers), on_close }
            p { class: "text-base leading-6 text-foreground/80", "{format_place_time(&post)}" }
            ShowProblemBox { attempt }
            button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: start, "{LABEL}" }
        }
    }
}
