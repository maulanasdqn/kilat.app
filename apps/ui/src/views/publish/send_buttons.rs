use dioxus::prelude::*;

use crate::api::plan_types::PostPlace;
use crate::api::post_calls::create_short_words;
use crate::api::post_types::Post;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::PriceTurn;
use crate::views::create::ShowPriceButton;
use crate::views::publish::place_words::WordTurn;
use crate::views::publish::plan_words::can_shorten;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::post_loader::SECOND;
use crate::views::video::ShowVideoChoice;
use crate::views::video::VideoChoice;

#[derive(Clone, Copy, PartialEq)]
pub struct SendTurns {
    pub words: WordTurn,
    pub price: PriceTurn,
}

#[component]
pub fn ShowSendButtons(
    post: Post,
    place: PostPlace,
    choice: Option<VideoChoice>,
    turns: SendTurns,
    labels: (String, String),
    on_send: EventHandler<()>,
    on_change: EventHandler<Post>,
) -> Element {
    let price = turns.price;
    let (label, long_label) = labels;
    let is_long = can_shorten(&post, place);
    rsx! {
        ShowProblemBox { attempt: price.attempt }
        if post.is_price_old {
            ShowMainPart { ShowPriceButton { id: post.id.clone(), turn: price, class: MAIN } }
        } else if is_long {
            ShowMainPart { ShowShortButton { id: post.id.clone(), place, turn: turns.words, on_change } }
            button { r#type: "button", class: SECOND, onclick: move |_| on_send.call(()), "{long_label}" }
        } else if let Some(choice) = choice {
            ShowVideoChoice { id: post.id.clone(), choice, is_busy: false, on_send }
        } else {
            ShowMainPart { button { r#type: "button", class: MAIN, onclick: move |_| on_send.call(()), "{label}" } }
        }
    }
}

#[component]
fn ShowShortButton(
    id: String,
    place: PostPlace,
    turn: WordTurn,
    on_change: EventHandler<Post>,
) -> Element {
    let short = use_attempt();
    let (mut must_write, mut is_editing) = (turn.must_write, turn.is_open);
    let make_short = move |_| {
        if must_write() {
            return is_editing.set(true);
        }
        let id = id.clone();
        short.start(async move {
            match create_short_words(&id, place).await {
                Err(error) if error.is_refused() => must_write.set(true),
                answer => on_change.call(answer?),
            }
            Ok(())
        });
    };
    let name = place.get_name();
    let label = if short.is_running() {
        "kilat writes it now".to_string()
    } else if must_write() {
        format!("Write my own words for {name}")
    } else {
        format!("Make it shorter for {name}")
    };
    rsx! {
        ShowProblemBox { attempt: short }
        button { r#type: "button", class: MAIN, disabled: short.is_running(), onclick: make_short, "{label}" }
    }
}
