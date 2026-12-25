use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::api::session::use_session;
use crate::api::video_types::VideoFile;
use crate::api::video_types::VideoMaker;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::changes::start_post_change;
use crate::views::create::changes::ShowChangeChips;
use crate::views::create::delete::ShowDeletePost;
use crate::views::create::editor::ShowPostCard;
use crate::views::create::moved_parts::ShowMovedFiles;
use crate::views::create::next_step::ShowNextStep;
use crate::views::create::open_claim::ShowOpenClaim;
use crate::views::create::post_wish::use_wish_end;
use crate::views::create::post_words::format_claim_count;
use crate::views::create::post_words::format_used_day;
use crate::views::create::post_words::READY;
use crate::views::create::price_read::use_price_turn;
use crate::views::create::price_read::PriceTurn;
use crate::views::create::price_read::ShowPriceButton;
use crate::views::create::waiting_post::find_wait_line;
use crate::views::create::waiting_post::ShowWaitingActions;
use crate::views::own_brands::ShowBrandLine;
use crate::views::publish::find_problem_page;
use crate::views::publish::format_plan_line;
use crate::views::publish::CHECK_VIDEO;
use crate::views::video::format_video_link;
use crate::views::video::use_post_video;
use crate::views::video::ShowVideoFrame;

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
    let price = use_price_turn(&post, on_change);
    let state = match (is_writing, is_late()) {
        (true, _) => "kilat changes the words…",
        (false, true) => "kilat saves your words…",
        _ => "Saved",
    };
    let used_day = format_used_day(&post);
    let is_waiting = use_session().is_brand_waiting();
    let plan = find_wait_line(&post, is_waiting).or_else(|| format_plan_line(&post));
    let used_day = used_day.or_else(|| is_waiting.then(|| READY.to_string()));
    let is_ready = !is_writing && !is_waiting && post.claims.is_empty();
    let video = use_post_video(post.id.clone());
    let watched = video.clone().filter(|file| file.has_file);
    let link = format_video_link(video.as_ref());
    let to = if link == format_video_link(None) {
        Route::VideoPage {
            id: post.id.clone(),
        }
    } else {
        Route::VideoFilePage {
            id: post.id.clone(),
        }
    };
    let has_media = watched.is_some() || post.product.image_source().is_some();
    let look = if has_media { WIDE_LOOK } else { "" };
    let can_make_video = is_ready && post.video_maker == VideoMaker::Open;
    rsx! {
        div { class: "flex items-center justify-between",
            ShowBackLink { to: Route::Create {}, label: "Create" }
            p { role: "status", class: "text-[0.9375rem] text-muted-foreground", "{state}" }
        }
        div { class: "flex flex-col gap-6 {look}",
            ShowBrandLine {}
            ShowPostHead { line: plan.or(used_day) }
            if let Some(problem) = post.problem.clone() {
                p { role: "alert", class: "rounded-lg bg-muted p-4 text-base leading-6 text-foreground", "{problem}" }
            }
            if let Some(file) = watched.clone() {
                div { class: MEDIA_PLACE, ShowVideoFrame { id: post.id.clone(), version: file.id } }
            }
            ShowPostCard { post: post.clone(), has_picture: watched.is_none(), is_waiting, is_locked: is_writing, is_open, is_late, on_change }
            if !is_open() {
                if post.moved.is_none() && !is_waiting {
                    ShowChangeChips { post: post.clone(), attempt, on_change }
                }
                if post.has_more_files() {
                    ShowMovedFiles { post: post.clone() }
                }
                ShowProblemBox { attempt }
                ShowProblemBox { attempt: price.attempt }
                if !is_waiting {
                    ShowOpenClaim { post: post.clone() }
                }
                if can_make_video {
                    Link { to, class: LINE, "{link}" }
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
    }
}

#[component]
fn ShowPostHead(line: Option<String>) -> Element {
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
        }
    }
}

#[component]
fn ShowPostActions(
    post: Post,
    video: Option<VideoFile>,
    attempt: Attempt,
    price: PriceTurn,
    on_change: EventHandler<Post>,
    on_check: EventHandler<()>,
) -> Element {
    let is_writing = post.state == PostState::Writing;
    let is_busy = is_writing || attempt.is_running();
    let claims = post.claims.len();
    let check = if claims == 1 {
        "Check one sentence".to_string()
    } else {
        format!("Check {claims} sentences")
    };
    let id = post.id.clone();
    let again = use_callback(move |()| {
        start_post_change((attempt, on_change), &id, (PostChange::Again, None));
    });
    let can_write = post.changes_left > 0;
    let post_id = post.id.clone();
    rsx! {
        ShowActionBar { class: "gap-1 lg:static lg:border-0 lg:py-0",
            if claims > 0 {
                ShowMainPart { button { r#type: "button", class: MAIN, disabled: is_busy, aria_label: "{check}. {format_claim_count(claims)}", onclick: move |_| on_check.call(()), "{check}" } }
            } else if post.has_video_claim() {
                ShowMainPart { Link { to: find_problem_page(&post), class: "{MAIN} grid place-items-center", "{CHECK_VIDEO}" } }
            } else if post.is_price_old && !is_busy {
                ShowMainPart { ShowPriceButton { id: post.id.clone(), turn: price, class: MAIN } }
            } else {
                ShowNextStep { post: post.clone(), video, attempt, is_busy, on_change }
            }
            if can_write {
                button { r#type: "button", class: "{TEXT_LINK} lg:hidden", disabled: is_busy, onclick: move |_| again.call(()), "Write it again" }
            }
        }
        ShowLastActions { id: post_id, can_write, is_writing, is_busy, on_again: again }
    }
}

#[component]
fn ShowLastActions(
    id: String,
    can_write: bool,
    is_writing: bool,
    is_busy: bool,
    on_again: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "hidden items-start gap-8 lg:flex",
            if can_write {
                button { r#type: "button", class: "{TEXT_LINK} lg:w-auto", disabled: is_busy, onclick: move |_| on_again.call(()), "Write it again" }
            }
            if !is_writing {
                div { class: "has-[[role=alert]]:flex-1", ShowDeletePost { id } }
            }
        }
    }
}
