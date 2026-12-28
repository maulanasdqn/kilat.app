use dioxus::prelude::*;

use crate::api::project_types::Board;
use crate::api::project_types::ProjectCard;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::projects::desk::use_desk;
use crate::views::projects::words::format_number;

pub fn format_smaller_loss(count: usize) -> String {
    if count == 1 {
        "1 smaller issue goes with it".to_string()
    } else {
        format!("{count} smaller issues go with it")
    }
}

pub fn format_family(board: &Board, card: &ProjectCard) -> Option<String> {
    if let Some(main) = board.find_main(card) {
        return Some(format!("part of {}", format_number(&board.project, main)));
    }
    let sum = board.count_smaller(&card.id)?;
    Some(format!("{} of {}", sum.done, sum.all))
}

#[component]
pub fn ShowFamily(card: ProjectCard, #[props(default)] class: &'static str) -> Element {
    let desk = use_desk();
    let board = desk.board.read();
    let Some(text) = format_family(&board, &card) else {
        return rsx! {};
    };
    let is_main = board.find_main(&card).is_none();
    rsx! {
        span { class: "relative inline-flex shrink-0 items-center gap-1 whitespace-nowrap text-foreground/85 {class}",
            if is_main {
                ShowIcon { name: IconName::ListChecks, class: "size-3.5 text-muted-foreground" }
                span { "{text}" }
                span { class: "sr-only", " smaller issues done" }
            } else {
                span { class: "first-letter:uppercase", "{text}" }
            }
        }
    }
}

#[cfg(test)]
#[path = "smaller_words_tests.rs"]
mod tests;
