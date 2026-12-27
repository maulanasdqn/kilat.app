use dioxus::prelude::*;

use crate::api::carousel_types::Card;
use crate::api::media::find_image_source;
use crate::views::carousel::get_words_color;
use crate::views::create::ShowPostPicture;

const SMALL: &str = "size-14 rounded-lg px-1.5";
const SMALL_WORDS: &str = "line-clamp-3 text-[0.6875rem] leading-[0.8125rem]";
const LARGE: &str = "size-20 rounded-lg px-2";
const LARGE_WORDS: &str = "line-clamp-4 text-[0.8125rem] leading-4";

#[component]
pub fn ShowCardPicture(
    card: Option<Card>,
    image: Option<String>,
    class: &'static str,
    #[props(default)] is_small: bool,
) -> Element {
    let Some(card) = card else {
        return rsx! { ShowPostPicture { image, class } };
    };
    if let Some(photo) = find_image_source(card.image_key.as_deref(), None) {
        return rsx! { ShowPostPicture { image: Some(photo), class } };
    }
    let words = get_words_color(&card.color);
    let (tile, look) = if is_small {
        (SMALL, SMALL_WORDS)
    } else {
        (LARGE, LARGE_WORDS)
    };
    rsx! {
        div { class: "flex shrink-0 items-center overflow-hidden {tile}", style: "background-color: {card.color}; color: {words}", aria_hidden: "true",
            span { class: "w-full break-words font-bold {look}", "{card.large}" }
        }
    }
}
