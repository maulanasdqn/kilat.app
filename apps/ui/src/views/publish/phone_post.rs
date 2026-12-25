use dioxus::prelude::*;

use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::browser::scroll_to_part;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::ShowMovedFiles;
use crate::views::create::ShowPostPicture;
use crate::views::publish::due::ShowUrgentPost;
use crate::views::publish::place_actions::ShowPlaceActions;
use crate::views::publish::place_words::use_word_turn;
use crate::views::publish::place_words::ShowLongNote;
use crate::views::publish::place_words::ShowPlaceWords;
use crate::views::publish::place_words::WORDS_ID;
use crate::views::publish::plan_words::find_plan_problem;
use crate::views::publish::plan_words::format_moment;
use crate::views::publish::planned::ShowPlannedPost;
use crate::views::publish::post_loader::use_one_post;
use crate::views::publish::post_loader::use_waiting_exit;
use crate::views::publish::post_loader::ShowNoPost;
use crate::views::publish::post_loader::ShowPostTitle;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::post_loader::SECOND;
use crate::views::publish::post_loader::TITLE;
use crate::views::publish::send_state::ShowSendState;
use crate::views::publish::send_words::format_send_help;
use crate::views::publish::stopped::ShowStoppedPost;
use crate::views::video::use_post_video;
use crate::views::video::ShowVideoFrame;

#[component]
pub fn ShowPhonePost(id: ReadSignal<String>) -> Element {
    use_waiting_exit(id);
    let mut post = use_one_post(id);
    let on_change = use_callback(move |changed: Post| post.set(Some(Ok(changed))));
    let found = post();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            match found {
                None => rsx! { ShowNoPost { error: None } },
                Some(Err(error)) => rsx! { ShowNoPost { error } },
                Some(Ok(post)) => rsx! { ShowPostTurn { post, on_change } },
            }
        }
    }
}

#[component]
pub fn ShowPostTurn(post: Post, on_change: EventHandler<Post>) -> Element {
    if post.plan.is_none() {
        return rsx! { ShowPosted { post } };
    }
    if let Some(problem) = post.send.problem.filter(|_| !post.has_open_claim()) {
        return rsx! { ShowStoppedPost { post, problem, on_change } };
    }
    if find_plan_problem(&post).is_some() {
        return rsx! {
            ShowBackLink { to: Route::Publish {}, label: "Publish" }
            h1 { class: TITLE, "This post needs you first" }
            ShowUrgentPost { post }
        };
    }
    match post.list_hand_places().first().copied() {
        Some(place) => rsx! {
            ShowPlaceTurn { key: "{place.get_name()}", post, place, on_change }
        },
        None if post.send.is_sending => rsx! { ShowSendState { post, on_change } },
        None => rsx! { ShowPlannedPost { post, on_change } },
    }
}

#[component]
fn ShowPosted(post: Post) -> Element {
    let is_posted = !post.posted.is_empty();
    let link = post.posted.last().and_then(|row| row.link.clone());
    let (title, detail) = if is_posted {
        (
            "It is out",
            "You find it in Publish, on the day it went out",
        )
    } else {
        ("This post has no plan", "Choose where to post it first")
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { class: TITLE, "{title}" }
            p { role: "status", class: "text-base leading-6 text-muted-foreground", "{detail}" }
        }
        div { class: "flex flex-col gap-3",
            if let Some(link) = link {
                a { href: "{link}", target: "_blank", rel: "noopener noreferrer", class: SECOND, "See it on your site" }
            }
            if is_posted {
                Link { to: Route::Create {}, class: MAIN, "Plan the next one" }
            } else {
                Link { to: Route::Places { id: post.id.clone() }, class: MAIN, "Plan this post" }
            }
            Link { to: Route::Publish {}, class: TEXT_LINK, "See my week" }
        }
    }
}

#[component]
fn ShowPlaceTurn(post: Post, place: PostPlace, on_change: EventHandler<Post>) -> Element {
    let name = place.get_name();
    let title = if post.is_due {
        format!("Time to post on {name}")
    } else {
        format!("Post on {name}")
    };
    let when = post.plan_time.as_ref().map(format_moment);
    let when = when.unwrap_or_default();
    let file = use_post_video(post.id.clone());
    let video = file.as_ref().filter(|file| file.has_file);
    let video = video.map(|file| file.id.clone());
    let has_own = post.find_place_words(place).is_some();
    let mut had_own = use_signal(|| has_own);
    use_effect(use_reactive!(|has_own| {
        if has_own && !*had_own.peek() {
            scroll_to_part(WORDS_ID);
        }
        had_own.set(has_own);
    }));
    let turn = use_word_turn();
    let help = format_send_help(&post, video.is_some());
    rsx! {
        ShowBackLink { to: Route::Publish {}, label: "Publish" }
        div { class: "flex items-center gap-4",
            ShowTurnPicture { post: post.clone(), has_video: video.is_some() }
            div { class: "flex min-w-0 flex-1 flex-col gap-1",
                ShowPostTitle { title }
                p { class: "text-base leading-6 text-muted-foreground", "Planned: {when}" }
            }
        }
        ShowLongNote { post: post.clone(), place, turn }
        ShowPlaceWords { post: post.clone(), place, turn, on_change }
        ShowTurnFiles { post: post.clone(), video }
        div { class: "flex flex-col gap-1 rounded-lg bg-muted p-4",
            p { class: "text-base font-semibold leading-6 text-foreground", "In {name}, hold the text box and tap Paste" }
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{help}" }
        }
        ShowPlaceActions { post, place, file, turn, on_change }
    }
}

#[component]
fn ShowTurnPicture(post: Post, has_video: bool) -> Element {
    let mut is_open = use_signal(|| false);
    let has_files = has_video || !post.list_work_files().is_empty();
    let Some(image) = post.product.image_source().filter(|_| !has_files) else {
        return rsx! {};
    };
    rsx! {
        button { r#type: "button", class: "shrink-0 cursor-pointer rounded-lg", aria_label: "Open the picture", onclick: move |_| is_open.set(true),
            ShowPostPicture { image: image.clone(), class: "size-20" }
        }
        if is_open() {
            ShowSheet { label: "The picture of your post", on_close: move |()| is_open.set(false),
                ShowSheetHead { title: "The picture of your post", on_close: move |()| is_open.set(false) }
                img { class: "max-h-[70dvh] w-full rounded-lg object-contain", src: "{image}", alt: "", referrerpolicy: "no-referrer" }
            }
        }
    }
}

#[component]
fn ShowTurnFiles(post: Post, video: Option<String>) -> Element {
    let has_files = !post.list_work_files().is_empty();
    rsx! {
        if let Some(version) = video {
            ShowVideoFrame { id: post.id.clone(), version }
        } else if has_files {
            ShowMovedFiles { post }
        }
    }
}
