use dioxus::prelude::*;

use crate::api::result_types::ResultRow;
use crate::route::Route;
use crate::views::results::result_picture::ShowCardPicture;
use crate::views::results::result_words::find_level;
use crate::views::results::result_words::format_no_numbers;
use crate::views::results::result_words::format_place_day;
use crate::views::results::result_words::format_reactions;
use crate::views::results::result_words::format_views;

pub const TITLE_LINK: &str = "line-clamp-2 break-words text-base font-semibold leading-6 \
    text-foreground hover:underline";
const LINE: &str = "text-[0.9375rem] leading-[1.375rem]";
const ADD_LINK: &str =
    "relative inline-flex min-h-11 w-fit items-center text-[0.9375rem] font-semibold \
    text-foreground underline underline-offset-4";

const ADD_BUTTON: &str = "inline-flex h-11 shrink-0 items-center rounded-lg border \
    border-foreground/40 px-4 text-[0.9375rem] font-semibold text-foreground hover:bg-muted";

pub fn build_page(row: &ResultRow) -> Route {
    Route::OneResult {
        id: row.post_id.clone(),
        turn: row.turn.clone(),
    }
}

pub fn get_level_look(row: &ResultRow) -> &'static str {
    match find_level(row) {
        Some(level) if level.is_good() => "text-brand",
        Some(_) => "text-foreground",
        None => "text-muted-foreground",
    }
}

#[component]
fn ShowAddLink(row: ResultRow, look: &'static str) -> Element {
    rsx! {
        if row.numbers.is_none() && !row.is_today {
            Link { to: build_page(&row), class: look, aria_label: "Add the numbers. {row.title}, {format_place_day(&row)}", "Add the numbers" }
        }
    }
}

#[component]
pub fn ShowMissingNumbers(row: ResultRow) -> Element {
    rsx! {
        div { class: "flex items-center justify-end gap-4",
            p { class: "{LINE} text-muted-foreground", "{format_no_numbers(&row)}" }
            ShowAddLink { row, look: ADD_BUTTON }
        }
    }
}

#[component]
pub fn ShowResultRow(row: ResultRow) -> Element {
    rsx! {
        article { class: "relative flex items-start gap-4 py-4",
            ShowCardPicture { card: row.card.clone(), image: row.image_source(), class: "size-20" }
            div { class: "flex min-w-0 flex-1 flex-col items-start",
                Link { to: build_page(&row), class: "{TITLE_LINK} after:absolute after:inset-0", "{row.title}" }
                if let Some(numbers) = row.numbers {
                    p { class: "{LINE} {get_level_look(&row)}", "{format_views(&row, &numbers)}" }
                    p { class: "{LINE} text-muted-foreground", "{format_reactions(&row, &numbers)}" }
                } else {
                    p { class: "{LINE} text-muted-foreground", "{format_no_numbers(&row)}" }
                }
                p { class: "{LINE} text-muted-foreground", "{format_place_day(&row)}" }
                ShowAddLink { row: row.clone(), look: ADD_LINK }
                ShowLiveLink { row }
            }
        }
    }
}

#[component]
pub fn ShowLiveLink(row: ResultRow) -> Element {
    let link = row.link.filter(|_| row.is_article);
    rsx! {
        if let Some(link) = link {
            a { href: "{link}", target: "_blank", rel: "noopener", class: ADD_LINK, aria_label: "Open the article: {row.title}", "Open the article" }
        }
    }
}
