use dioxus::prelude::*;

use crate::api::answer_news::PastAnswer;
use crate::api::post_way::use_post_way;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;
use crate::views::yes::page::AskedTurn;
use crate::views::yes::past_words::find_past_title;
use crate::views::yes::past_words::format_lost_note;
use crate::views::yes::past_words::format_past_line;
use crate::views::yes::reader::show_title;
use crate::views::yes::reader::ShowOpenBrand;
use crate::views::yes::wish::ShowSmallPost;
use crate::views::yes::words::format_left_posts;

const LEFT: &str = "text-base leading-6 text-foreground";

pub fn use_past_step(mut turn: Signal<AskedTurn>) -> Callback<PastAnswer> {
    use_callback(move |past: PastAnswer| {
        turn.write().add_past(past);
        show_title();
    })
}

#[component]
pub fn ShowPastAnswer(past: PastAnswer, left: usize, turn: Signal<AskedTurn>) -> Element {
    let on_next = move |()| {
        turn.write().past = None;
        show_title();
    };
    let title = find_past_title(past.step);
    let line = format_past_line(&past);
    let note = format_lost_note(&past);
    rsx! {
        div { class: "flex flex-col gap-1",
            ShowOpenBrand {}
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "{title}" }
            p { class: "text-base leading-6 text-muted-foreground [overflow-wrap:anywhere]", "{line}" }
        }
        ShowSmallPost { post: past.row.post }
        if let Some(note) = note {
            p { class: "{LEFT} [overflow-wrap:anywhere]", "{note}" }
        }
        ShowPastEnd { left, on_next }
    }
}

#[component]
fn ShowPastEnd(left: usize, on_next: EventHandler<()>) -> Element {
    let is_link = use_post_way().is_link();
    if left == 0 && is_link {
        return rsx! { p { class: LEFT, "{format_left_posts(left)}" } };
    }
    rsx! {
        div { class: "flex-1" }
        ShowActionBar {
            ShowMainPart {
                if left == 0 {
                    Link { to: Route::Publish {}, class: MAIN, "See my week" }
                } else {
                    p { class: "{LEFT} pb-3", "{format_left_posts(left)}" }
                    button { r#type: "button", class: MAIN, onclick: move |_| on_next.call(()), "Read the next post" }
                }
            }
        }
    }
}
