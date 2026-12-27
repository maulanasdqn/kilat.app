use dioxus::prelude::*;

use crate::api::carousel_calls::create_carousel;
use crate::api::carousel_calls::save_carousel_use;
use crate::api::post_types::Post;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::carousel::card_stop::find_card_stop;
use crate::views::carousel::card_stop::CardStop;
use crate::views::carousel::card_words::format_offer;
use crate::views::create::can_change_picture;
use crate::views::create::use_allowance;
use crate::views::create::ShowWriteStop;
use crate::views::create::MAIN;

pub const LINE: &str = "h-12 w-full cursor-pointer rounded-lg border border-foreground/40 px-3 \
    text-base font-semibold text-foreground hover:bg-muted disabled:opacity-60";

fn use_offer_tap(
    attempt: Attempt,
    (is_stopped, has_cards): (bool, bool),
    on_change: EventHandler<Post>,
) -> Callback<String> {
    let pages = navigator();
    use_callback(move |id: String| {
        if is_stopped {
            pages.push(Route::EmptyCredits { posts: 0, post: id });
            return;
        }
        attempt.start(async move {
            let changed = if has_cards {
                save_carousel_use(&id, true).await?
            } else {
                create_carousel(&id).await?
            };
            on_change.call(changed);
            Ok(())
        });
    })
}

#[component]
pub fn ShowCarouselOffer(
    post: Post,
    #[props(default)] is_main: bool,
    on_change: EventHandler<Post>,
) -> Element {
    let attempt = use_attempt();
    let allowance = use_allowance();
    let old = post.carousel.as_ref();
    let has_cards = old.is_some_and(|old| !old.cards.is_empty());
    let is_owner = use_session().can_choose_plan();
    let stop = find_card_stop(allowance.as_ref(), is_owner).filter(|_| !has_cards);
    let is_stopped = stop == Some(CardStop::Credits);
    let on_tap = use_offer_tap(attempt, (is_stopped, has_cards), on_change);
    if !can_change_picture(&post) {
        return rsx! {};
    }
    if stop == Some(CardStop::Email) {
        return rsx! { ShowWriteStop { allowance } };
    }
    let (name, look) = if is_main && post.has_wanted_cards() {
        ("Make the pictures", MAIN)
    } else if is_main {
        ("Try again", MAIN)
    } else {
        ("Make a carousel", LINE)
    };
    let label = if has_cards {
        "Use your carousel".to_string()
    } else {
        format_offer(name, allowance.as_ref())
    };
    rsx! {
        div { class: "flex flex-col gap-3",
            ShowProblemBox { attempt }
            button { r#type: "button", class: look, disabled: attempt.is_running(), onclick: move |_| on_tap.call(post.id.clone()), "{label}" }
        }
    }
}
