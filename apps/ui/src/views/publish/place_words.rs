use dioxus::prelude::*;

use crate::api::plan_types::PostPlace;
use crate::api::post_calls::save_place_words;
use crate::api::post_types::Post;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::ShowMovedWords;
use crate::views::create::AREA;
use crate::views::publish::plan_words::format_long_words;
use crate::views::publish::plan_words::format_other_words;
use crate::views::publish::post_loader::MAIN;

pub const WORDS_ID: &str = "words-to-send";

const TITLE_LINE: &str = "text-base font-semibold leading-6 text-foreground focus:outline-none";
const STILL_LONG: &str = "kilat could not make this short enough";
const LINK: &str =
    "inline-flex min-h-11 w-fit cursor-pointer items-center text-base font-semibold \
    text-foreground hover:underline";

#[derive(Clone, Copy, PartialEq)]
pub struct WordTurn {
    pub is_open: Signal<bool>,
    pub must_write: Signal<bool>,
}

pub fn use_word_turn() -> WordTurn {
    WordTurn {
        is_open: use_signal(|| false),
        must_write: use_signal(|| false),
    }
}

#[component]
pub fn ShowLongNote(post: Post, place: PostPlace, turn: WordTurn) -> Element {
    let Some(problem) = format_long_words(place, &post) else {
        return rsx! {};
    };
    rsx! {
        div { role: "status", class: "flex items-start gap-3 rounded-lg bg-warning/15 p-4",
            span { class: "mt-0.5 shrink-0 text-warning", ShowIcon { name: IconName::CircleAlert } }
            div { class: "flex min-w-0 flex-col gap-1",
                p { class: "text-base font-semibold leading-6 text-foreground", "{problem}" }
                if (turn.must_write)() {
                    p { class: "text-base leading-6 text-foreground", "{STILL_LONG}" }
                }
            }
        }
    }
}

#[component]
pub fn ShowPlaceWords(
    post: Post,
    place: PostPlace,
    turn: WordTurn,
    #[props(default = true)] has_title: bool,
    on_change: EventHandler<Post>,
) -> Element {
    let mut is_open = turn.is_open;
    let name = place.get_name();
    let has_own = post.find_place_words(place).is_some();
    let is_long = format_long_words(place, &post).is_some();
    let title = if has_own {
        format!("Your words for {name}")
    } else {
        "Your words".to_string()
    };
    let words = post.build_place_text(place);
    rsx! {
        section { class: "flex flex-col gap-1",
            h2 { id: WORDS_ID, tabindex: "-1", class: if has_title || has_own { TITLE_LINE } else { "sr-only" }, "{title}" }
            if post.is_fixed() {
                ShowMovedWords { post: post.clone() }
            } else {
                p { class: "whitespace-pre-line break-words text-base leading-6 text-foreground/80", "{words}" }
            }
            if let Some(line) = format_other_words(&post, place) {
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{line}" }
            }
            if !post.is_fixed() && (is_long || has_own) {
                button { r#type: "button", class: LINK, onclick: move |_| is_open.set(true), "Change the words for {name}" }
            }
        }
        if is_open() {
            ShowPlaceEditor { post: post.clone(), place, on_change, on_close: move |()| is_open.set(false) }
        }
    }
}

#[component]
fn ShowPlaceEditor(
    post: Post,
    place: PostPlace,
    on_change: EventHandler<Post>,
    on_close: EventHandler<()>,
) -> Element {
    let mut text = use_signal(|| post.build_place_text(place));
    let attempt = use_attempt();
    let title = format!("Your words for {}", place.get_name());
    let count = text.read().trim().chars().count();
    let max = place.find_max_letters();
    let is_long = max.is_some_and(|max| count > max);
    let line = max.map_or_else(String::new, |max| format!("{count} of {max} letters"));
    let tone = if is_long {
        "text-warning"
    } else {
        "text-muted-foreground"
    };
    let save = move |event: FormEvent| {
        event.prevent_default();
        let id = post.id.clone();
        attempt.start(async move {
            on_change.call(save_place_words(&id, (place, &text())).await?);
            on_close.call(());
            Ok(())
        });
    };
    rsx! {
        ShowSheet { label: title.clone(), on_close,
            ShowSheetHead { title: title.clone(), on_close }
            form { class: "flex flex-col gap-4", onsubmit: save,
                div { class: "flex flex-col gap-2",
                    textarea { id: "place-words", aria_label: "{title}", aria_describedby: "place-count", class: "{AREA} min-h-48", maxlength: 3000, value: "{text}", oninput: move |event| text.set(event.value()) }
                    p { id: "place-count", class: "text-[0.9375rem] leading-6 {tone}", "{line}" }
                }
                ShowProblemBox { attempt }
                button { r#type: "submit", class: MAIN, disabled: is_long || count == 0 || attempt.is_running(), "Save" }
            }
        }
    }
}
