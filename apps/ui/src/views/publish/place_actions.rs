use dioxus::prelude::*;

use crate::api::plan_calls::save_posted;
use crate::api::plan_types::PostPlace;
use crate::api::post_calls::create_short_words;
use crate::api::post_types::Post;
use crate::api::video_types::VideoFile;
use crate::browser::copy_to_clipboard;
use crate::browser::show_part;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::find_late_price;
use crate::views::create::use_price_turn;
use crate::views::create::ShowPriceButton;
use crate::views::publish::phone_send::send_post;
use crate::views::publish::place_words::WordTurn;
use crate::views::publish::plan_words::can_shorten;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::post_loader::SECOND;
use crate::views::publish::time_sheet::format_time_action;
use crate::views::publish::time_sheet::ShowTimeSheet;
use crate::views::video::find_video_choice;
use crate::views::video::ShowVideoChoice;

const POSTED_ID: &str = "posted";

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
        let sent = sent.clone();
        let text = sent.build_place_text(place);
        copy_to_clipboard(&text);
        spawn(async move {
            let answer = send_post(&sent, (&text, has_video)).await;
            toasts.show(IconName::CircleCheck, answer.text);
            if !answer.is_closed {
                show_part(POSTED_ID);
            }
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
    let short = use_attempt();
    let short_id = post.id.clone();
    let (mut must_write, mut is_editing) = (turn.must_write, turn.is_open);
    let make_short = move |_| {
        if must_write() {
            return is_editing.set(true);
        }
        let id = short_id.clone();
        short.start(async move {
            match create_short_words(&id, place).await {
                Err(error) if error.is_refused() => must_write.set(true),
                answer => on_change.call(answer?),
            }
            Ok(())
        });
    };
    let name = place.get_name();
    let short_label = if short.is_running() {
        "kilat writes it now".to_string()
    } else if must_write() {
        format!("Write my own words for {name}")
    } else {
        format!("Make it shorter for {name}")
    };
    let is_long = can_shorten(&post, place);
    let send_label = if is_long {
        "Send it as it is".to_string()
    } else {
        format!("Send it to {name}")
    };
    let later = format_time_action(post.is_due);
    rsx! {
        ShowActionBar {
            ShowProblemBox { attempt }
            ShowProblemBox { attempt: price.attempt }
            if post.is_price_old {
                ShowMainPart { ShowPriceButton { id: post.id.clone(), turn: price, class: MAIN } }
            } else if is_long {
                ShowMainPart {
                    ShowProblemBox { attempt: short }
                    button { r#type: "button", class: MAIN, disabled: short.is_running(), onclick: make_short, "{short_label}" }
                }
                button { r#type: "button", class: SECOND, disabled: short.is_running(), onclick: move |_| send.call(()), "{send_label}" }
            } else if let Some(choice) = choice {
                ShowVideoChoice { id: post.id.clone(), choice, is_busy: false, on_send: send }
            } else {
                ShowMainPart { button { r#type: "button", class: MAIN, onclick: move |_| send.call(()), "{send_label}" } }
            }
            div { id: POSTED_ID, class: "short:scroll-mb-28",
                button { r#type: "button", class: SECOND, disabled: attempt.is_running(), onclick: save, "I posted it" }
            }
            button { r#type: "button", class: TEXT_LINK, onclick: move |_| is_open.set(true), "{later}" }
        }
        if is_open() {
            ShowTimeSheet { post: post.clone(), on_change, on_close: move |()| is_open.set(false) }
        }
    }
}
