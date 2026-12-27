use dioxus::prelude::*;

use crate::api::allowance_types::Allowance;
use crate::api::carousel_types::Card;
use crate::api::client::fetch_json;
use crate::api::post_types::Post;
use crate::api::post_types::PostRequest;
use crate::api::result_types::ResultPage;
use crate::api::session::use_api;
use crate::api::write_kind::WriteKind;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::create::post_words::format_allowance;
use crate::views::create::post_words::format_kind_label;
use crate::views::create::post_words::format_post_title;
use crate::views::results::find_level;
use crate::views::results::ShowCardPicture;
use crate::views::results::UsualLevel;

const RESULTS: &str = "/results?days=90&sort=views&max=100";
const LINK: &str = "min-h-11 w-full cursor-pointer text-center text-base font-semibold \
    text-foreground underline underline-offset-4 disabled:opacity-60";

fn find_gain(page: &ResultPage, id: &str) -> Option<String> {
    let rows = page.rows.iter().filter(|row| row.post_id == id);
    let best = rows.max_by_key(|row| row.numbers.map(|numbers| numbers.views))?;
    let level = find_level(best).filter(|level| level.is_good());
    level.map(UsualLevel::format_title)
}

fn format_need(allowance: Option<&Allowance>) -> Option<String> {
    let credits = allowance?.credits.as_ref()?;
    let (price, left) = (credits.get_price(WriteKind::Carousel), credits.left);
    (left < price).then(|| format!("A carousel needs {price} credits. You have {left}"))
}

#[component]
pub fn ShowLikedCarousel(post: Post, card: Option<Card>) -> Element {
    let answer = use_api(|| fetch_json::<ResultPage>(RESULTS));
    let found = answer.read();
    let page = found.as_ref().and_then(|found| found.as_ref().ok());
    let gain = page.and_then(|page| find_gain(page, &post.id));
    rsx! {
        div { class: "flex items-center gap-4",
            ShowCardPicture { card, image: post.product.image_source(), class: "size-20" }
            div { class: "min-w-0 flex-1",
                p { class: "line-clamp-3 break-words text-base font-semibold leading-6 text-foreground", "{format_post_title(&post)}" }
                if let Some(gain) = gain {
                    p { class: "text-[0.9375rem] leading-[1.375rem] text-brand", "{gain}" }
                }
            }
        }
    }
}

#[component]
pub fn ShowCarouselButtons(
    attempt: Attempt,
    allowance: Option<Allowance>,
    draft: Signal<PostRequest>,
    main_class: &'static str,
) -> Element {
    let is_running = attempt.is_running();
    let allowance = allowance.as_ref();
    let can_make = allowance.is_none_or(|allowance| allowance.has_room(WriteKind::Carousel));
    let line = allowance.map(format_allowance).unwrap_or_default();
    let label = format_kind_label("Make my carousel", (allowance, WriteKind::Carousel));
    let single = "Write a post with one picture";
    let single = format_kind_label(single, (allowance, WriteKind::Post));
    let mut set_cards = move |has_cards| {
        if draft.peek().has_cards != has_cards {
            draft.write().has_cards = has_cards;
        }
    };
    rsx! {
        div { class: main_class,
            ShowProblemBox { attempt }
            if can_make {
                div { onclick: move |_| set_cards(true),
                    ShowSubmitButton { label, is_running, is_stopped: false }
                }
            } else {
                if let Some(need) = format_need(allowance) {
                    p { class: "text-base leading-6 text-foreground", "{need}" }
                }
                div { onclick: move |_| set_cards(false),
                    ShowSubmitButton { label: single.clone(), is_running, is_stopped: false }
                }
            }
        }
        if can_make {
            button { r#type: "submit", class: LINK, disabled: is_running, onclick: move |_| set_cards(false), "{single}" }
        }
        p { class: "min-h-6 text-center text-[0.9375rem] leading-6 text-muted-foreground", "{line}" }
    }
}

#[cfg(test)]
#[path = "like_carousel_tests.rs"]
mod tests;
