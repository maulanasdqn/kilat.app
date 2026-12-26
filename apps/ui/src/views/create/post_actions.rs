use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::api::video_types::VideoFile;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::Attempt;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::changes::start_post_change;
use crate::views::create::delete::ShowDeletePost;
use crate::views::create::next_step::ShowNextStep;
use crate::views::create::post_ready::MAIN;
use crate::views::create::post_words::format_claim_count;
use crate::views::create::price_read::PriceTurn;
use crate::views::create::price_read::ShowPriceButton;
use crate::views::publish::find_problem_page;
use crate::views::publish::CHECK_VIDEO;

#[component]
pub fn ShowPostActions(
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
    let can_write = post.changes_left > 0 && post.find_carousel().is_none();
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
