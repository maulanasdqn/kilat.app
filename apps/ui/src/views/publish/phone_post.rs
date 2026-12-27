use dioxus::prelude::*;

use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::browser::scroll_to_part;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::carousel::ShowCardFiles;
use crate::views::create::ShowMovedFiles;
use crate::views::create::ShowPostPicture;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::computer_open::has_mouse;
use crate::views::publish::computer_turn::ShowComputerTurn;
use crate::views::publish::done_line::use_turn_change;
use crate::views::publish::done_line::ShowDoneLine;
use crate::views::publish::due::ShowUrgentPost;
use crate::views::publish::place_actions::ShowPlaceActions;
use crate::views::publish::place_words::use_word_turn;
use crate::views::publish::place_words::ShowLongNote;
use crate::views::publish::place_words::ShowPlaceWords;
use crate::views::publish::place_words::WORDS_ID;
use crate::views::publish::plan_words::find_plan_problem;
use crate::views::publish::planned::ShowPlannedPost;
use crate::views::publish::post_loader::use_one_post;
use crate::views::publish::post_loader::use_waiting_exit;
use crate::views::publish::post_loader::ShowNoPost;
use crate::views::publish::post_loader::ShowPostTitle;
use crate::views::publish::post_loader::TITLE;
use crate::views::publish::posted::ShowPosted;
use crate::views::publish::round_words::format_turn_line;
use crate::views::publish::round_words::format_turn_title;
use crate::views::publish::send_state::ShowSendState;
use crate::views::publish::send_words::format_send_help;
use crate::views::publish::sold_out::ShowSoldOut;
use crate::views::publish::sold_out::ShowStockWait;
use crate::views::publish::stopped::ShowStoppedPost;
use crate::views::video::use_post_video;
use crate::views::video::ShowVideoFrame;
use crate::views::yes::ShowHeldPost;

pub const TURN_PAGE: &str =
    "mx-auto flex w-full max-w-2xl flex-col gap-6 has-[[data-turn=computer]]:max-w-[57rem]";

#[component]
pub fn ShowPhonePost(id: ReadSignal<String>) -> Element {
    use_waiting_exit(id);
    let mut post = use_one_post(id);
    let on_change = use_callback(move |changed: Post| post.set(Some(Ok(changed))));
    let found = post();
    rsx! {
        div { class: TURN_PAGE,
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
    let (is_shut, on_change) = use_turn_change(post.round.len(), on_change);
    rsx! {
        if is_shut() {
            div { class: "fixed inset-0 z-50", aria_hidden: "true" }
        }
        ShowTurnPage { post, on_change }
    }
}

#[component]
fn ShowTurnPage(post: Post, on_change: EventHandler<Post>) -> Element {
    if post.is_stock_waiting() || post.is_stock_back() {
        return rsx! { ShowStockWait { post } };
    }
    if post.is_stock_stopped() {
        return rsx! { ShowSoldOut { post, on_change } };
    }
    if post.plan.is_none() {
        return rsx! { ShowPosted { post, on_change } };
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
    if post.is_held() {
        return rsx! { ShowHeldPost { post, on_change } };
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
fn ShowPlaceTurn(post: Post, place: PostPlace, on_change: EventHandler<Post>) -> Element {
    let device = use_resource(has_mouse);
    match device() {
        None => rsx! { ShowLoadingRows {} },
        Some(true) => rsx! { ShowComputerTurn { post, place, on_change } },
        Some(false) => rsx! { ShowPhoneTurn { post, place, on_change } },
    }
}

#[component]
fn ShowPhoneTurn(post: Post, place: PostPlace, on_change: EventHandler<Post>) -> Element {
    let name = place.get_name();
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
    let help = format_send_help(&post, (video.is_some(), place));
    rsx! {
        ShowBackLink { to: Route::Publish {}, label: "Publish" }
        ShowDoneLine { post: post.clone(), on_change }
        div { class: "flex items-center gap-4",
            ShowTurnPicture { post: post.clone(), has_video: video.is_some() }
            div { class: "flex min-w-0 flex-1 flex-col gap-1",
                ShowPostTitle { title: format_turn_title(&post, place) }
                p { class: "text-base leading-6 text-muted-foreground", "{format_turn_line(&post)}" }
            }
        }
        ShowLongNote { post: post.clone(), place, turn }
        ShowPlaceWords { post: post.clone(), place, turn, on_change }
        ShowTurnFiles { post: post.clone(), place, video }
        div { class: "flex flex-col gap-1 rounded-lg bg-muted p-4",
            p { class: "text-base font-semibold leading-6 text-foreground", "In {name}, hold the text box and tap Paste" }
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{help}" }
        }
        ShowPlaceActions { post, place, file, turn, on_change }
    }
}

#[component]
pub fn ShowTurnPicture(post: Post, has_video: bool) -> Element {
    let mut is_open = use_signal(|| false);
    let has_files = has_video || post.has_shown_files();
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
pub fn ShowTurnFiles(post: Post, place: PostPlace, video: Option<String>) -> Element {
    let has_files = !post.list_work_files().is_empty();
    if post.find_carousel().is_some() {
        return rsx! { ShowCardFiles { post, place } };
    }
    rsx! {
        if let Some(version) = video {
            ShowVideoFrame { id: post.id.clone(), version }
        } else if has_files {
            ShowMovedFiles { post }
        }
    }
}
