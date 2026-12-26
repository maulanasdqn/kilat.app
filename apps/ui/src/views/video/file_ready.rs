use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::post_way::use_post_way;
use crate::api::video_calls::build_file_path;
use crate::api::video_calls::save_video_seen;
use crate::api::video_types::FileWords;
use crate::api::video_types::VideoFile;
use crate::browser_media::save_media_file;
use crate::browser_media::send_shared_files;
use crate::browser_media::stop_sound;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::find_late_price;
use crate::views::create::find_next_page;
use crate::views::create::use_price_turn;
use crate::views::create::ShowOpenClaim;
use crate::views::create::ShowPriceButton;
use crate::views::publish::find_problem_page;
use crate::views::publish::format_plan_line;
use crate::views::publish::CHECK_VIDEO;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;

const LINK: &str = "inline-flex min-h-11 cursor-pointer items-center text-base font-semibold \
    text-foreground underline-offset-4 hover:underline disabled:opacity-60";
const SOUND_NOTE: &str = "It has no sound. You can add music in the app where you post it";
const OLD_POST_NOTE: &str = "Your post has new words. This video has the words from before";
const OLD_NOTE: &str = "You changed the video after this. Make it again to see the new words here";

#[component]
pub fn ShowVideoFrame(id: String, version: String) -> Element {
    let path = use_post_way().build_video_path(&id);
    let mark = if path.contains('?') { '&' } else { '?' };
    let source = format!("{path}{mark}version={version}");
    rsx! {
        video { class: "mx-auto aspect-[9/16] w-[13.5rem] rounded-lg bg-black sm:w-72", src: "{source}", aria_label: "Your video", controls: true, autoplay: true, muted: true, r#loop: true, "playsinline": "true", onmounted: move |_| stop_sound() }
    }
}

#[component]
pub fn ShowReadyVideo(
    id: ReadSignal<String>,
    file: VideoFile,
    post: Option<Post>,
    on_post: EventHandler<Post>,
) -> Element {
    use_hook(move || {
        spawn(async move {
            let _ = save_video_seen(&id.peek().clone()).await;
        })
    });
    let note = match (file.is_current, file.words) {
        (false, _) => OLD_NOTE,
        (true, FileWords::Old) => OLD_POST_NOTE,
        (true, FileWords::Same) => SOUND_NOTE,
    };
    let is_checked = |post: &&Post| !post.is_price_old && !post.has_video_claim();
    let saved = post.as_ref().filter(is_checked).cloned();
    rsx! {
        div { class: "flex items-center justify-between",
            ShowBackLink { to: Route::PostPage { id: id() }, label: "Your post" }
            if let Some(post) = saved {
                ShowSaveVideo { post, on_post }
            }
        }
        h1 { class: TITLE, "Your video is ready" }
        ShowVideoFrame { id: id(), version: file.id.clone() }
        p { class: "text-center text-[0.9375rem] leading-6 text-muted-foreground", "{note}" }
        if let Some(post) = post {
            ShowReadyActions { post, on_post }
        }
    }
}

#[component]
fn ShowSaveVideo(post: Post, on_post: EventHandler<Post>) -> Element {
    let toasts = use_toasts();
    let mut is_busy = use_signal(|| false);
    let save = move |_| {
        if let Some(late) = find_late_price(&post) {
            return on_post.call(late);
        }
        let path = build_file_path(&post.id);
        spawn(async move {
            is_busy.set(true);
            if send_shared_files("", std::slice::from_ref(&path))
                .await
                .is_empty()
            {
                save_media_file(&path);
                toasts.show(IconName::CircleCheck, "The video is in your downloads");
            }
            is_busy.set(false);
        });
    };
    rsx! {
        button { r#type: "button", class: LINK, disabled: is_busy(), onclick: save,
            if is_busy() {
                "Your video loads…"
            } else {
                span { class: "sm:hidden", "Save to my phone" }
                span { class: "hidden sm:inline", "Save the video" }
            }
        }
    }
}

#[component]
fn ShowReadyActions(post: Post, on_post: EventHandler<Post>) -> Element {
    let price = use_price_turn(&post, on_post);
    let plan = format_plan_line(&post);
    let (to, label) = find_next_page(&post);
    let is_planned = post.plan.is_some();
    let has_claim = post.has_video_claim();
    rsx! {
        ShowOpenClaim { post: post.clone() }
        ShowActionBar {
            if let Some(plan) = plan {
                p { class: "text-base font-semibold leading-6 text-foreground", "{plan}" }
            }
            ShowMainPart {
                ShowProblemBox { attempt: price.attempt }
                if has_claim {
                    Link { to: find_problem_page(&post), class: MAIN, "{CHECK_VIDEO}" }
                } else if post.is_price_old {
                    ShowPriceButton { id: post.id.clone(), turn: price, class: MAIN }
                } else {
                    div { class: "grid grid-cols-2 gap-3",
                        Link { to: Route::VideoPage { id: post.id.clone() }, class: SECOND, "Change the video" }
                        Link { to, class: MAIN, if is_planned { "{label}" } else { "Plan it" } }
                    }
                }
            }
        }
    }
}
