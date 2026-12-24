use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::video_calls::build_file_path;
use crate::api::video_calls::save_video_seen;
use crate::api::video_types::VideoFile;
use crate::browser_media::save_media_file;
use crate::browser_media::send_shared_file;
use crate::browser_media::stop_sound;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::create::find_next_page;
use crate::views::publish::format_plan_line;
use crate::views::publish::ACTIONS;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;

const LINK: &str = "inline-flex min-h-11 cursor-pointer items-center text-base font-semibold \
    text-foreground underline-offset-4 hover:underline disabled:opacity-60";
const SOUND_NOTE: &str = "It has no sound. You can add music in the app where you post it";
const OLD_NOTE: &str = "You changed the video after this. Make it again to see the new words here";

#[component]
pub fn ShowVideoFrame(id: String, version: String) -> Element {
    let source = format!("{}?version={version}", build_file_path(&id));
    rsx! {
        video { class: "mx-auto aspect-[9/16] w-[13.5rem] rounded-lg bg-black sm:w-72", src: "{source}", aria_label: "Your video", controls: true, autoplay: true, muted: true, r#loop: true, "playsinline": "true", onmounted: move |_| stop_sound() }
    }
}

#[component]
pub fn ShowReadyVideo(id: ReadSignal<String>, file: VideoFile, post: Option<Post>) -> Element {
    use_hook(move || {
        spawn(async move {
            let _ = save_video_seen(&id.peek().clone()).await;
        })
    });
    let note = if file.is_current {
        SOUND_NOTE
    } else {
        OLD_NOTE
    };
    rsx! {
        div { class: "flex items-center justify-between",
            ShowBackLink { to: Route::PostPage { id: id() }, label: "Your post" }
            ShowSaveVideo { id }
        }
        h1 { class: TITLE, "Your video is ready" }
        ShowVideoFrame { id: id(), version: file.id.clone() }
        p { class: "text-center text-[0.9375rem] leading-6 text-muted-foreground", "{note}" }
        ShowReadyActions { id, post }
    }
}

#[component]
fn ShowSaveVideo(id: ReadSignal<String>) -> Element {
    let toasts = use_toasts();
    let mut is_busy = use_signal(|| false);
    let save = move |_| async move {
        is_busy.set(true);
        let path = build_file_path(&id());
        if send_shared_file("", &path).await.is_empty() {
            save_media_file(&path);
            toasts.show(IconName::CircleCheck, "The video is in your downloads");
        }
        is_busy.set(false);
    };
    let label = if is_busy() {
        "Your video loads…"
    } else {
        "Save to my phone"
    };
    rsx! {
        button { r#type: "button", class: LINK, disabled: is_busy(), onclick: save, "{label}" }
    }
}

#[component]
fn ShowReadyActions(id: ReadSignal<String>, post: Option<Post>) -> Element {
    let plan = post.as_ref().and_then(format_plan_line);
    let next = post.as_ref().map(find_next_page);
    let is_planned = post.is_some_and(|post| post.plan.is_some());
    rsx! {
        div { class: ACTIONS,
            if let Some(plan) = plan {
                p { class: "text-base font-semibold leading-6 text-foreground", "{plan}" }
            }
            div { class: "grid grid-cols-2 gap-3",
                Link { to: Route::VideoPage { id: id() }, class: SECOND, "Change the video" }
                if let Some((to, label)) = next {
                    Link { to, class: MAIN, if is_planned { "{label}" } else { "Plan it" } }
                }
            }
        }
    }
}
