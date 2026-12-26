use dioxus::prelude::*;

use crate::api::carousel_calls::create_carousel;
use crate::api::carousel_calls::save_carousel_use;
use crate::api::post_types::Post;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::carousel::card_words::format_offer;
use crate::views::create::can_change_picture;
use crate::views::create::use_allowance;

pub const LINE: &str = "h-12 w-full cursor-pointer rounded-lg border border-foreground/40 px-3 \
    text-base font-semibold text-foreground hover:bg-muted disabled:opacity-60";

#[component]
pub fn ShowCarouselOffer(post: Post, on_change: EventHandler<Post>) -> Element {
    let attempt = use_attempt();
    let allowance = use_allowance();
    let old = post.carousel.as_ref();
    let has_cards = old.is_some_and(|old| !old.cards.is_empty());
    let problem = old.and_then(|old| old.problem.clone());
    let problem = problem.filter(|_| !has_cards);
    if !can_change_picture(&post) {
        return rsx! {};
    }
    let label = if has_cards {
        "Use your carousel".to_string()
    } else {
        format_offer(allowance.as_ref())
    };
    let id = post.id.clone();
    let start = move |_| {
        let id = id.clone();
        attempt.start(async move {
            let changed = if has_cards {
                save_carousel_use(&id, true).await?
            } else {
                create_carousel(&id).await?
            };
            on_change.call(changed);
            Ok(())
        });
    };
    rsx! {
        div { class: "flex flex-col gap-3",
            if let Some(problem) = problem {
                p { role: "alert", class: "rounded-lg bg-muted p-4 text-base leading-6 text-foreground", "{problem} It cost nothing" }
            }
            ShowProblemBox { attempt }
            button { r#type: "button", class: LINE, disabled: attempt.is_running(), onclick: start, "{label}" }
        }
    }
}
