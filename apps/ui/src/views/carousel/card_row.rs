use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::post_way::use_post_way;
use crate::views::carousel::card_words::find_shown_place;

const ROW: &str = "-mx-4 flex snap-x snap-mandatory scroll-px-4 list-none gap-3 overflow-x-auto \
    px-4 pb-1 [scrollbar-width:none] sm:mx-0 sm:scroll-px-0 sm:px-0 lg:grid lg:grid-cols-3 \
    lg:overflow-visible";
const CARD: &str = "block aspect-[4/5] w-full rounded-lg bg-muted object-cover";
const TAP: &str = "block w-full cursor-pointer rounded-lg outline-none focus-visible:ring-2 \
    focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background";

pub fn list_card_names(post: &Post) -> Vec<String> {
    let cards = post.find_carousel().map(|carousel| &carousel.cards);
    let cards = cards.into_iter().flatten().enumerate();
    let names = cards.map(|(place, card)| {
        let words = format!("{} {}", card.large, card.small);
        format!("Picture {}: {}", place + 1, words.trim())
    });
    names.collect()
}

#[component]
pub fn ShowCardRow(post: Post, on_open: Option<EventHandler<usize>>) -> Element {
    let mut shown = use_signal(|| 0_usize);
    let paths = use_post_way().list_card_paths(&post);
    let names = list_card_names(&post);
    let count = paths.len();
    let place = shown().min(count.saturating_sub(1)) + 1;
    let update = move |event: Event<ScrollData>| {
        let width = f64::from(event.client_width());
        let full = f64::from(event.scroll_width());
        let place = find_shown_place((event.scroll_left(), width, full), count);
        if place != *shown.peek() {
            shown.set(place);
        }
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            ul { class: ROW, tabindex: "0", aria_label: "The pictures of your carousel", onscroll: update,
                for (place , (path , name)) in paths.into_iter().zip(names).enumerate() {
                    li { key: "{place}", class: "w-[17.5rem] shrink-0 snap-start short:w-56 lg:w-auto",
                        if let Some(on_open) = on_open {
                            button { r#type: "button", class: TAP, aria_label: "Change picture {place + 1}", onclick: move |_| on_open.call(place),
                                img { class: CARD, src: "{path}", alt: "{name}", width: "1080", height: "1350" }
                            }
                        } else {
                            img { class: CARD, src: "{path}", alt: "{name}", width: "1080", height: "1350" }
                        }
                    }
                }
            }
            p { class: "text-center text-base font-semibold leading-6 text-foreground lg:hidden", "{place} of {count}" }
        }
    }
}
