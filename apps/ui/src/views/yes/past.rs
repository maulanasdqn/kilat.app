use dioxus::prelude::*;

use crate::api::answer_news::PastAnswer;
use crate::api::post_way::use_post_way;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;
use crate::views::yes::page::AskedTurn;
use crate::views::yes::past_words::find_note_reader;
use crate::views::yes::past_words::find_past_title;
use crate::views::yes::past_words::format_first_note;
use crate::views::yes::past_words::format_lost_note;
use crate::views::yes::past_words::format_past_line;
use crate::views::yes::past_words::format_sent_note;
use crate::views::yes::reader::show_title;
use crate::views::yes::reader::ShowOpenBrand;
use crate::views::yes::wish::ShowSmallPost;
use crate::views::yes::words::format_left_posts;

const SEND: &str = "min-h-14 w-full cursor-pointer rounded-lg border border-foreground/40 px-4 \
    py-3 text-base font-semibold text-foreground hover:bg-muted disabled:cursor-not-allowed \
    disabled:opacity-60";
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
    let first_note = format_first_note(&past);
    rsx! {
        div { class: "flex flex-col gap-1",
            ShowOpenBrand {}
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "{title}" }
            p { class: "text-base leading-6 text-muted-foreground [overflow-wrap:anywhere]", "{line}" }
        }
        if let Some(note) = first_note {
            p { class: "{LEFT} [overflow-wrap:anywhere]", "{note}" }
        }
        ShowSmallPost { post: past.row.post.clone() }
        ShowLostNote { past }
        ShowPastEnd { left, on_next }
    }
}

#[component]
fn ShowLostNote(past: PastAnswer) -> Element {
    let mut is_sent = use_signal(|| false);
    let attempt = use_attempt();
    let way = use_post_way();
    let Some(note) = format_lost_note(&past) else {
        return rsx! {};
    };
    let reader = find_note_reader(&past);
    let step = past.step;
    let send = move |_| {
        let (way, past) = (way.clone(), past.clone());
        attempt.start(async move {
            let text = past.note.unwrap_or_default();
            way.send_note(&past.row.post.id, &text).await?;
            is_sent.set(true);
            Ok(())
        });
    };
    let sent = reader.clone().filter(|_| is_sent());
    let line = sent.map_or(note, |reader| format_sent_note(step, &reader));
    rsx! {
        p { role: "status", class: "{LEFT} [overflow-wrap:anywhere]", "{line}" }
        if let Some(reader) = reader.filter(|_| !is_sent()) {
            button { r#type: "button", class: "{SEND} [overflow-wrap:anywhere]", disabled: attempt.is_running(), onclick: send, "Send my note to {reader}" }
            ShowProblemBox { attempt }
        }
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
