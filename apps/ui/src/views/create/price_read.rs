use dioxus::prelude::*;

use crate::api::post_calls::read_post_price;
use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::views::account::attempt::use_steady_attempt;
use crate::views::account::attempt::Attempt;

#[derive(Clone, Copy, PartialEq)]
pub struct PriceTurn {
    pub attempt: Attempt,
    on_change: EventHandler<Post>,
}

impl PriceTurn {
    pub fn start(self, id: String) {
        self.attempt.start(async move {
            self.on_change.call(read_post_price(&id).await?);
            Ok(())
        });
    }
}

pub fn use_price_turn(post: &Post, on_change: EventHandler<Post>) -> PriceTurn {
    let turn = PriceTurn {
        attempt: use_steady_attempt(),
        on_change,
    };
    let id = post.id.clone();
    let is_open = post.is_price_old && post.state == PostState::Ready;
    use_effect(use_reactive!(|(id, is_open)| {
        if is_open {
            turn.start(id);
        }
    }));
    turn
}

#[component]
pub fn ShowPriceButton(id: String, turn: PriceTurn, class: &'static str) -> Element {
    let has_problem = turn.attempt.has_problem();
    rsx! {
        button { r#type: "button", class, disabled: !has_problem, onclick: move |_| turn.start(id.clone()),
            if has_problem { "Read the price again" } else { "kilat reads your price…" }
        }
    }
}
