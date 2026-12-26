use dioxus::prelude::*;

use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::api::video_types::VideoFile;
use crate::browser::copy_to_clipboard;
use crate::browser::show_part;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::find_late_price;
use crate::views::create::use_price_turn;
use crate::views::publish::phone_send::send_post;
use crate::views::publish::place_words::WordTurn;
use crate::views::publish::post_loader::use_posted_turn;
use crate::views::publish::post_loader::SECOND;
use crate::views::publish::send_buttons::SendTurns;
use crate::views::publish::send_buttons::ShowSendButtons;
use crate::views::publish::time_sheet::format_time_action;
use crate::views::publish::time_sheet::ShowTimeSheet;
use crate::views::video::find_video_choice;

const POSTED_ID: &str = "posted";

fn send_to_place(sent: &Post, (place, has_video): (PostPlace, bool), toasts: Toasts) {
    let sent = sent.clone();
    let text = sent.build_place_text(place);
    copy_to_clipboard(&text);
    spawn(async move {
        let answer = send_post(&sent, (&text, has_video, Some(place))).await;
        toasts.show(IconName::CircleCheck, answer.text);
        if !answer.is_closed {
            show_part(POSTED_ID);
        }
    });
}

fn build_send_labels(place: PostPlace) -> (String, String) {
    (
        format!("Send it to {}", place.get_name()),
        "Send it as it is".to_string(),
    )
}

#[component]
pub fn ShowPlaceActions(
    post: Post,
    place: PostPlace,
    file: Option<VideoFile>,
    turn: WordTurn,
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
        send_to_place(&sent, (place, has_video), toasts);
    });
    let save = use_posted_turn((&post.id, place), attempt, on_change);
    let labels = build_send_labels(place);
    let turns = SendTurns { words: turn, price };
    let later = format_time_action(&post);
    rsx! {
        ShowActionBar {
            ShowProblemBox { attempt }
            ShowSendButtons { post: post.clone(), place, choice, turns, labels, on_send: send, on_change }
            div { id: POSTED_ID, class: "short:scroll-mb-28",
                button { r#type: "button", class: SECOND, disabled: attempt.is_running(), onclick: move |_| save.call(()), "I posted it" }
            }
            button { r#type: "button", class: TEXT_LINK, onclick: move |_| is_open.set(true), "{later}" }
        }
        if is_open() {
            ShowTimeSheet { post: post.clone(), on_change, on_close: move |()| is_open.set(false) }
        }
    }
}
