use dioxus::prelude::*;

use crate::api::plan_calls::save_posted;
use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::api::video_types::VideoFile;
use crate::browser::copy_to_clipboard;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::find_late_price;
use crate::views::create::use_price_turn;
use crate::views::create::ShowMovedFiles;
use crate::views::create::ShowMovedWords;
use crate::views::create::ShowPostPicture;
use crate::views::create::ShowPriceButton;
use crate::views::publish::due::ShowUrgentPost;
use crate::views::publish::phone_send::send_post;
use crate::views::publish::plan_words::find_plan_problem;
use crate::views::publish::plan_words::format_long_words;
use crate::views::publish::plan_words::format_moment;
use crate::views::publish::post_loader::use_one_post;
use crate::views::publish::post_loader::ShowNoPost;
use crate::views::publish::post_loader::ACTIONS;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::post_loader::SECOND;
use crate::views::publish::post_loader::TITLE;
use crate::views::publish::time_sheet::format_time_action;
use crate::views::publish::time_sheet::ShowTimeSheet;
use crate::views::video::find_video_choice;
use crate::views::video::use_post_video;
use crate::views::video::ShowVideoChoice;
use crate::views::video::ShowVideoFrame;

#[component]
pub fn ShowPhonePost(id: ReadSignal<String>) -> Element {
    let mut post = use_one_post(id);
    let on_change = use_callback(move |changed: Post| post.set(Some(Ok(changed))));
    let found = post();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            match found {
                None => rsx! { ShowNoPost { error: None } },
                Some(Err(error)) => rsx! { ShowNoPost { error } },
                Some(Ok(post)) => {
                    let place = post.plan.as_ref().and_then(|plan| plan.places.first().copied());
                    match place {
                        None => rsx! { ShowPosted { post } },
                        Some(_) if find_plan_problem(&post).is_some() => rsx! {
                            ShowBackLink { to: Route::Publish {}, label: "Publish" }
                            h1 { class: TITLE, "This post needs you first" }
                            ShowUrgentPost { post }
                        },
                        Some(place) => rsx! { ShowPlaceTurn { key: "{place.get_name()}", post, place, on_change } },
                    }
                }
            }
        }
    }
}

#[component]
fn ShowPosted(post: Post) -> Element {
    let is_posted = !post.posted.is_empty();
    let (title, detail) = if is_posted {
        (
            "It is out",
            "You find it in Publish, on the day you posted it",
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
    let words = post.words.build_text();
    let file = use_post_video(post.id.clone());
    let video = file.as_ref().filter(|file| file.has_file);
    let video = video.map(|file| file.id.clone());
    let has_files = !post.list_work_files().is_empty();
    let help = match (&video, &post.product.image_key) {
        (Some(_), _) => "The button below copies your words and opens the video",
        (None, Some(_)) => "The button below copies your words and opens the picture",
        _ => "The button below copies your words",
    };
    let help = if post.is_thread() {
        "The button below copies the first part. Then copy each next part from the list above"
    } else {
        help
    };
    rsx! {
        ShowBackLink { to: Route::Publish {}, label: "Publish" }
        div { class: "flex flex-col gap-2",
            h1 { class: TITLE, "{title}" }
            p { class: "text-base leading-6 text-muted-foreground", "Planned: {when}" }
        }
        if let Some(version) = video.clone() {
            ShowVideoFrame { id: post.id.clone(), version }
        } else if has_files {
            ShowMovedFiles { post: post.clone() }
        } else if let Some(image) = post.product.image_source() {
            ShowPostPicture { image, class: "aspect-square w-full sm:max-w-sm" }
        }
        section { class: "flex flex-col gap-1",
            h2 { class: "text-base font-semibold leading-6 text-foreground", "Your words" }
            if post.is_fixed() {
                ShowMovedWords { post: post.clone() }
            } else {
                p { class: "whitespace-pre-line break-words text-base leading-6 text-foreground/80", "{words}" }
            }
            if let Some(problem) = format_long_words(place, &post) {
                p { role: "status", class: "text-base leading-6 text-warning", "{problem}" }
                if !post.is_fixed() {
                    Link { to: Route::PostPage { id: post.id.clone() }, class: "{TEXT_LINK} self-start", "Change the words" }
                }
            }
        }
        div { class: "flex flex-col gap-1 rounded-lg bg-muted p-4",
            p { class: "text-base font-semibold leading-6 text-foreground", "In {name}, hold the text box and tap Paste" }
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{help}" }
        }
        ShowPlaceActions { post, place, file, on_change }
    }
}

#[component]
fn ShowPlaceActions(
    post: Post,
    place: PostPlace,
    file: Option<VideoFile>,
    on_change: EventHandler<Post>,
) -> Element {
    let has_video = file.as_ref().is_some_and(|file| file.has_file);
    let choice = file.as_ref().and_then(find_video_choice);
    let mut is_open = use_signal(|| false);
    let attempt = use_attempt();
    let price = use_price_turn(&post, on_change);
    let toasts = use_toasts();
    let sent = post.clone();
    let send = use_callback(move |()| {
        if let Some(late) = find_late_price(&sent) {
            return on_change.call(late);
        }
        let sent = sent.clone();
        copy_to_clipboard(&sent.build_sent_text());
        spawn(async move {
            let answer = send_post(&sent, has_video).await;
            toasts.show(IconName::CircleCheck, answer.text);
        });
    });
    let id = post.id.clone();
    let save = move |_| {
        let id = id.clone();
        attempt.start(async move {
            on_change.call(save_posted(&id, place).await?);
            Ok(())
        });
    };
    let later = format_time_action(post.is_due);
    rsx! {
        div { class: ACTIONS,
            ShowProblemBox { attempt }
            ShowProblemBox { attempt: price.attempt }
            if post.is_price_old {
                ShowPriceButton { id: post.id.clone(), turn: price, class: MAIN }
            } else if let Some(choice) = choice {
                ShowVideoChoice { id: post.id.clone(), choice, is_busy: false, on_send: send }
            } else {
                button { r#type: "button", class: MAIN, onclick: move |_| send.call(()), "Send it to {place.get_name()}" }
            }
            button { r#type: "button", class: SECOND, disabled: attempt.is_running(), onclick: save, "I posted it" }
            button { r#type: "button", class: TEXT_LINK, onclick: move |_| is_open.set(true), "{later}" }
        }
        if is_open() {
            ShowTimeSheet { post: post.clone(), on_change, on_close: move |()| is_open.set(false) }
        }
    }
}
