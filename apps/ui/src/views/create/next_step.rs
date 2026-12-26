use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::post_calls::save_used;
use crate::api::post_types::Post;
use crate::api::session::use_session;
use crate::api::video_types::VideoFile;
use crate::browser::copy_to_clipboard;
use crate::route::Route;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::Attempt;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::post_ready::MAIN;
use crate::views::create::price_read::find_late_price;
use crate::views::publish::send_post;
use crate::views::publish::ShowDeviceWords;
use crate::views::video::find_video_choice;
use crate::views::video::ShowVideoChoice;
use crate::views::video::VideoChoice;

const SECOND: &str = "block min-h-11 w-full cursor-pointer py-2.5 text-center text-base \
    font-semibold text-foreground hover:underline lg:h-14 lg:w-auto lg:shrink-0 lg:rounded-lg \
    lg:border lg:border-foreground/40 lg:px-6 lg:py-3.5 lg:hover:bg-muted lg:hover:no-underline";

async fn send_post_out(post: Post, has_video: bool) -> Result<(Post, &'static str), ApiError> {
    let sent = send_post(&post, (&post.build_sent_text(), has_video, None)).await;
    if sent.is_closed {
        return Ok((post, sent.text));
    }
    Ok((save_used(&post.id).await?, sent.text))
}

pub fn find_next_page(post: &Post) -> (Route, &'static str) {
    let id = post.id.clone();
    match (&post.plan, post.is_due) {
        (None, _) if post.is_out() => (Route::Places { id }, "Post it again"),
        (None, _) => (Route::Places { id }, "Plan this post"),
        (Some(_), true) if post.send.problem.is_some() => {
            (Route::PhonePost { id }, "See what to do")
        }
        (Some(_), true) => (Route::PhonePost { id }, "Post it from this phone"),
        (Some(_), _) if post.send.is_missed => (Route::Planned { id }, "Choose a new day"),
        (Some(_), false) => (Route::Planned { id }, "See the plan"),
    }
}

fn can_send_now(post: &Post) -> bool {
    let is_planned = post.plan.is_some() && !post.is_due;
    is_planned && !post.is_held() && !post.is_fully_auto()
}

#[component]
pub fn ShowNextStep(
    post: Post,
    video: Option<VideoFile>,
    attempt: Attempt,
    is_busy: bool,
    on_change: EventHandler<Post>,
) -> Element {
    let toasts = use_toasts();
    let pages = use_navigator();
    let (to, label) = find_next_page(&post);
    let must_get_yes = use_session().must_get_yes();
    let can_post_now = post.plan.is_none() && !must_get_yes;
    let used = post.clone();
    let has_video = video.as_ref().is_some_and(|file| file.has_file);
    let choice = video.as_ref().and_then(find_video_choice);
    let is_asking = use_signal(|| false);
    let use_words = use_callback(move |()| {
        if let Some(late) = find_late_price(&used) {
            return on_change.call(late);
        }
        let used = used.clone();
        copy_to_clipboard(&used.words.build_text());
        attempt.start(async move {
            let (changed, text) = send_post_out(used, has_video).await?;
            on_change.call(changed);
            toasts.show(IconName::CircleCheck, text);
            Ok(())
        });
    });
    let has_choice = choice.is_some();
    let on_next = move |()| {
        pages.push(to.clone());
    };
    if let Some(choice) = choice.filter(|_| is_asking()) {
        return rsx! { ShowAskStep { id: post.id.clone(), choice, is_busy, is_asking, on_send: use_words } };
    }
    rsx! {
        ShowStepButtons { post, label, is_busy, can_post_now, has_choice, is_asking, on_send: use_words, on_next }
    }
}

#[component]
fn ShowAskStep(
    id: String,
    choice: VideoChoice,
    is_busy: bool,
    mut is_asking: Signal<bool>,
    on_send: Callback<()>,
) -> Element {
    rsx! {
        ShowVideoChoice { id, choice, is_busy, on_send }
        button { r#type: "button", class: TEXT_LINK, onclick: move |_| is_asking.set(false), "Go back" }
    }
}

#[component]
fn ShowStepButtons(
    post: Post,
    label: &'static str,
    is_busy: bool,
    can_post_now: bool,
    has_choice: bool,
    mut is_asking: Signal<bool>,
    on_send: Callback<()>,
    on_next: EventHandler<()>,
) -> Element {
    let start = move |_| {
        if has_choice {
            return is_asking.set(true);
        }
        on_send.call(());
    };
    let phone = Route::PhonePost {
        id: post.id.clone(),
    };
    rsx! {
        div { class: "contents lg:flex lg:items-start lg:gap-3 lg:[&>:first-child]:flex-1",
            ShowMainPart { button { r#type: "button", class: MAIN, disabled: is_busy, onclick: move |_| on_next.call(()), ShowDeviceWords { text: label } } }
            if can_post_now {
                button { r#type: "button", class: SECOND, disabled: is_busy, onclick: start, "Post it now" }
            } else if can_send_now(&post) {
                Link { to: phone, class: SECOND, "Post it now" }
            }
        }
    }
}
