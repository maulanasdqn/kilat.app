use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::api::session::use_session;
use crate::api::video_types::VideoFile;
use crate::api::video_types::VideoMaker;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::carousel::ShowCarouselOffer;
use crate::views::create::article::ShowArticleOffer;
use crate::views::create::changes::ShowChangeChips;
use crate::views::create::delete::ShowDeletePost;
use crate::views::create::editor::ShowPostCard;
use crate::views::create::left_words::use_left_words;
use crate::views::create::left_words::ShowLeftWords;
use crate::views::create::moved_parts::ShowMovedFiles;
use crate::views::create::open_claim::ShowOpenClaim;
use crate::views::create::post_actions::ShowPostActions;
use crate::views::create::post_wish::use_wish_end;
use crate::views::create::post_words::format_used_day;
use crate::views::create::post_words::READY;
use crate::views::create::price_read::use_price_turn;
use crate::views::create::price_read::PriceTurn;
use crate::views::create::source_ad::ShowSourceAd;
use crate::views::create::waiting_post::find_wait_line;
use crate::views::create::waiting_post::ShowWaitingActions;
use crate::views::own_brands::ShowBrandLine;
use crate::views::own_brands::ShowFactOffer;
use crate::views::publish::format_plan_line;
use crate::views::video::format_video_link;
use crate::views::video::use_post_video;
use crate::views::video::ShowVideoFrame;
use crate::views::yes::ShowOwnerNote;

pub const MAIN: &str = "h-14 w-full cursor-pointer rounded-lg bg-primary text-base font-semibold \
    text-primary-foreground hover:bg-primary/85 disabled:cursor-not-allowed disabled:opacity-60";

const LINE: &str = "grid h-12 w-full place-items-center rounded-lg border border-foreground/40 \
    text-base font-semibold text-foreground hover:bg-muted";

const WIDE_LOOK: &str =
    "wide-post lg:relative lg:min-h-[min(35rem,calc(100dvh-10rem))] lg:pl-[calc(46%+2.5rem)]";
const MEDIA_PLACE: &str = "lg:absolute lg:left-0 lg:top-0 lg:w-[46%]";

#[component]
pub fn ShowReadyPost(
    post: Post,
    is_open: Signal<bool>,
    on_change: EventHandler<Post>,
    on_check: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let is_late = use_signal(|| false);
    let is_writing = post.state == PostState::Writing;
    use_wish_end(&post);
    let left = use_left_words(&post);
    let price = use_price_turn(&post, on_change);
    let is_waiting = use_session().is_brand_waiting();
    let is_ready = !is_writing && !is_waiting && post.claims.is_empty();
    let video = use_post_video(post.id.clone());
    let watched = video.clone().filter(|file| file.has_file);
    let has_media = watched.is_some() || post.product.image_source().is_some();
    let look = if has_media { WIDE_LOOK } else { "" };
    rsx! {
        ShowSaveState { is_writing, is_late: is_late() }
        div { class: "flex flex-col gap-6 {look}",
            ShowBrandLine {}
            ShowPostHead { line: find_head_line(&post, is_waiting), ad_id: post.ad_id.clone() }
            if let Some(problem) = post.problem.clone().or_else(|| post.find_card_problem()) {
                p { role: "alert", class: "rounded-lg bg-muted p-4 text-base leading-6 text-foreground", "{problem}" }
            }
            ShowOwnerNote { post: post.clone(), on_change }
            if !is_waiting && !is_open() {
                ShowLeftWords { id: post.id.clone(), left: left.clone(), on_change }
            }
            if let Some(file) = watched.clone() {
                div { class: MEDIA_PLACE, ShowVideoFrame { id: post.id.clone(), version: file.id } }
            }
            ShowPostCard { post: post.clone(), marked: left.lines, has_picture: watched.is_none(), is_waiting, is_locked: is_writing, is_open, is_late, on_change }
            if !is_open() {
                ShowReadyActions { post, video, attempt, price, is_waiting, is_ready, is_writing, on_change, on_check }
            }
        }
    }
}

fn find_head_line(post: &Post, is_waiting: bool) -> Option<String> {
    let plan = find_wait_line(post, is_waiting).or_else(|| format_plan_line(post));
    let used_day = format_used_day(post).or_else(|| is_waiting.then(|| READY.to_string()));
    plan.or(used_day)
}

#[component]
fn ShowSaveState(is_writing: bool, is_late: bool) -> Element {
    let state = match (is_writing, is_late) {
        (true, _) => "kilat changes the words…",
        (false, true) => "kilat saves your words…",
        _ => "Saved",
    };
    rsx! {
        div { class: "flex items-center justify-between",
            ShowBackLink { to: Route::Create {}, label: "Create" }
            p { role: "status", class: "text-[0.9375rem] text-muted-foreground", "{state}" }
        }
    }
}

fn build_video_route(id: String, link: &str) -> Route {
    if link == format_video_link(None) {
        return Route::VideoPage { id };
    }
    Route::VideoFilePage { id }
}

#[component]
fn ShowReadyActions(
    post: Post,
    video: Option<VideoFile>,
    attempt: Attempt,
    price: PriceTurn,
    is_waiting: bool,
    is_ready: bool,
    is_writing: bool,
    on_change: EventHandler<Post>,
    on_check: EventHandler<()>,
) -> Element {
    let is_watched = video.as_ref().is_some_and(|file| file.has_file);
    let link = format_video_link(video.as_ref());
    let to = build_video_route(post.id.clone(), link);
    let can_make_video = is_ready && post.video_maker == VideoMaker::Open;
    rsx! {
        ShowReadyFixes { post: post.clone(), attempt, price, is_waiting, on_change }
        if is_ready && !is_watched && !post.has_lost_cards() {
            ShowCarouselOffer { post: post.clone(), on_change }
        }
        if is_ready && !is_waiting {
            ShowArticleOffer { post: post.clone() }
        }
        if can_make_video {
            Link { to, class: LINE, "{link}" }
        }
        if is_ready && post.plan.is_none() && post.moved.is_none() {
            ShowFactOffer { id: post.id.clone() }
        }
        if !is_writing {
            div { class: "lg:hidden", ShowDeletePost { id: post.id.clone() } }
        }
        if is_waiting {
            ShowWaitingActions { post, video }
        } else {
            ShowPostActions { post, video, attempt, price, on_change, on_check }
        }
    }
}

#[component]
fn ShowReadyFixes(
    post: Post,
    attempt: Attempt,
    price: PriceTurn,
    is_waiting: bool,
    on_change: EventHandler<Post>,
) -> Element {
    rsx! {
        if post.moved.is_none() && !is_waiting {
            ShowChangeChips { post: post.clone(), attempt, on_change }
        }
        if post.has_more_files() {
            ShowMovedFiles { post: post.clone() }
        }
        ShowProblemBox { attempt }
        ShowProblemBox { attempt: price.attempt }
        if !is_waiting {
            ShowOpenClaim { post }
        }
    }
}

#[component]
fn ShowPostHead(line: Option<String>, ad_id: Option<String>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: "text-2xl font-bold leading-8 tracking-tight text-foreground", "Your post" }
            p { class: "text-base leading-6 text-muted-foreground",
                if let Some(line) = line {
                    "{line}"
                } else {
                    span { class: "lg:hidden", "Tap the words to change them" }
                    span { class: "hidden lg:inline", "Click the words to change them" }
                }
            }
            ShowSourceAd { ad_id }
        }
    }
}
