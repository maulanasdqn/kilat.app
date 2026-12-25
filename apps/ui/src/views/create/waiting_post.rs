use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::video_types::VideoFile;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::create::post_ready::MAIN;
use crate::views::create::post_words::format_post_state;
use crate::views::publish::copy_post;
use crate::views::publish::format_copy_label;
use crate::views::publish::SECOND;

pub const WAIT_LINE: &str = "Does not go out, because this brand waits";

pub fn find_wait_line(post: &Post, is_waiting: bool) -> Option<String> {
    let has_plan = is_waiting && post.plan.is_some();
    has_plan.then(|| WAIT_LINE.to_string())
}

pub fn format_state_line(post: &Post, is_waiting: bool) -> String {
    find_wait_line(post, is_waiting).unwrap_or_else(|| format_post_state(post))
}

#[component]
pub fn ShowWaitingActions(post: Post, video: Option<VideoFile>) -> Element {
    let toasts = use_toasts();
    let has_video = video.is_some_and(|file| file.has_file);
    let label = format_copy_label(&post, has_video);
    let start = move |_| toasts.show(IconName::CircleCheck, copy_post(&post, has_video));
    rsx! {
        ShowActionBar { class: "lg:static lg:border-0 lg:py-0",
            ShowMainPart { Link { to: Route::Plans {}, class: "{MAIN} grid place-items-center", "Open this brand again" } }
            button { r#type: "button", class: SECOND, onclick: start, "{label}" }
        }
    }
}

#[cfg(test)]
#[path = "waiting_post_tests.rs"]
mod tests;
