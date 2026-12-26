use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::api::post_way::use_post_way;
use crate::api::post_way::PostWay;
use crate::browser_time::wait_for_moment;
use crate::local_time::is_time_over;
use crate::views::account::attempt::use_steady_attempt;
use crate::views::account::attempt::Attempt;

#[derive(Clone, Copy, PartialEq)]
pub struct PriceTurn {
    pub attempt: Attempt,
    way: Signal<PostWay>,
    on_change: EventHandler<Post>,
}

impl PriceTurn {
    pub fn start(self, id: String) {
        self.attempt.start(async move {
            let way = self.way.peek().clone();
            self.on_change.call(way.read_price(&id).await?);
            Ok(())
        });
    }
}

fn build_old_price(post: &Post) -> Post {
    Post {
        is_price_old: true,
        price_ends_at: None,
        ..post.clone()
    }
}

pub fn find_late_price(post: &Post) -> Option<Post> {
    let end = post.price_ends_at.as_deref()?;
    is_time_over(end).then(|| build_old_price(post))
}

fn use_price_end(post: &Post, on_change: EventHandler<Post>) {
    let late = build_old_price(post);
    let end_price = use_callback(move |()| on_change.call(late.clone()));
    let end = post.price_ends_at.clone();
    use_resource(use_reactive!(|(end,)| async move {
        if let Some(end) = end {
            wait_for_moment(&end).await;
            end_price.call(());
        }
    }));
}

pub fn use_price_turn(post: &Post, on_change: EventHandler<Post>) -> PriceTurn {
    let way = use_post_way();
    let turn = PriceTurn {
        way: use_signal(|| way),
        attempt: use_steady_attempt(),
        on_change,
    };
    use_price_end(post, on_change);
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
