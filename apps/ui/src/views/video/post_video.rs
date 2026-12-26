use dioxus::prelude::*;

use crate::api::post_way::use_post_way;
use crate::api::session::use_api;
use crate::api::video_types::VideoFile;
use crate::route::Route;
use crate::ui::action_bar::ShowMainPart;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::video::file_words::VideoChoice;

pub fn use_post_video(id: String) -> Option<VideoFile> {
    let way = use_post_way();
    let found = use_api(move || {
        let (id, way) = (id.clone(), way.clone());
        async move { way.load_video(&id).await }
    });
    let found = found.read();
    let answer = found.as_ref()?.as_ref();
    answer.ok().cloned().flatten()
}

#[component]
pub fn ShowVideoChoice(
    id: String,
    choice: VideoChoice,
    is_busy: bool,
    on_send: EventHandler<()>,
) -> Element {
    let to = if choice.has_new_file {
        Route::VideoFilePage { id }
    } else {
        Route::VideoPage { id }
    };
    rsx! {
        p { role: "status", class: "text-base font-semibold leading-6 text-foreground", "{choice.title}" }
        ShowMainPart {
            div { class: "grid grid-cols-2 gap-3",
                button { r#type: "button", class: SECOND, disabled: is_busy, onclick: move |_| on_send.call(()), "{choice.send_label}" }
                Link { to, class: MAIN, "{choice.label}" }
            }
        }
    }
}
