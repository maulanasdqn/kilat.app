use dioxus::prelude::*;

use crate::api::carousel_types::Card;
use crate::api::carousel_types::MAX_LARGE;
use crate::api::carousel_types::MAX_SMALL;
use crate::api::post_types::Post;
use crate::browser::wait_for_millis;
use crate::views::carousel::card_words::format_large_left;
use crate::views::carousel::card_words::format_small_left;

pub const LARGE_FIELD: &str = "card-large";
const SMALL_FIELD: &str = "card-small";
const TYPE_MILLIS: u32 = 300;
const WORDS: &str = "w-full resize-none rounded-lg border border-foreground/40 bg-card px-4 py-3 \
    text-base leading-6 text-foreground outline-none focus:border-primary";
const HEAD: &str = "flex items-baseline justify-between gap-3";
const LABEL: &str = "text-base font-semibold leading-6 text-foreground";
const NOTE: &str = "text-[0.9375rem] leading-6 text-muted-foreground";

#[component]
pub fn ShowPreview(post: Post, place: usize, card: Signal<Card>) -> Element {
    let path = post.build_preview_path((place, &card.read()));
    let first = path.clone();
    let mut shown = use_signal(move || first);
    use_resource(use_reactive!(|path| async move {
        if path != *shown.peek() {
            wait_for_millis(TYPE_MILLIS).await;
            shown.set(path);
        }
    }));
    rsx! {
        img { class: "mx-auto aspect-[4/5] h-[14rem] shrink-0 rounded-lg bg-muted object-cover short:h-40", src: "{shown}", alt: "Your picture now" }
    }
}

#[component]
pub fn ShowCardFields(card: Signal<Card>) -> Element {
    let (large, small) = (card.read().large.clone(), card.read().small.clone());
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: HEAD,
                label { r#for: LARGE_FIELD, class: LABEL, "Large words" }
                p { id: "large-left", class: NOTE, "{format_large_left(&large)}" }
            }
            textarea { id: LARGE_FIELD, class: WORDS, rows: 2, maxlength: i64::try_from(MAX_LARGE).unwrap_or(0), aria_describedby: "large-left", value: "{large}", oninput: move |event| card.write().large = event.value().replace('\n', " ") }
        }
        div { class: "flex flex-col gap-2",
            div { class: HEAD,
                label { r#for: SMALL_FIELD, class: LABEL, "Small words" }
                p { id: "small-left", class: NOTE, "{format_small_left(&small)}" }
            }
            textarea { id: SMALL_FIELD, class: WORDS, rows: 2, maxlength: i64::try_from(MAX_SMALL).unwrap_or(0), aria_describedby: "small-left", value: "{small}", oninput: move |event| card.write().small = event.value().replace('\n', " ") }
        }
    }
}
