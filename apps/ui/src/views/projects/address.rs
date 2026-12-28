use dioxus::prelude::*;

use crate::api::project_types::Board;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::projects::desk::Desk;
use crate::views::projects::desk::DeskSheet;
use crate::views::projects::filter::BoardFilter;
use crate::views::projects::words::get_card_words;

pub fn find_first_sheet(board: &Board, number: Option<i64>) -> Option<DeskSheet> {
    let number = number?;
    let card = board.cards.iter().find(|card| card.number == number)?;
    Some(DeskSheet::Card(card.id.clone()))
}

pub fn use_address(desk: Desk, now: &BoardFilter) {
    let pages = navigator();
    let toasts = use_toasts();
    let is_lost = use_hook(|| now.card.is_some() && desk.sheet.peek().is_none());
    use_effect(move || {
        if is_lost {
            let words = get_card_words(desk.board.peek().project.template);
            let text = format!("This {} is not in the project now", words.one);
            spawn(async move { toasts.show(IconName::CircleAlert, text) });
        }
    });
    let now = now.to_string();
    use_effect(use_reactive!(|now| {
        let filter = desk.build_address();
        if filter.to_string() != now {
            let id = desk.board.peek().project.id.clone();
            pages.replace(Route::Project { id, filter });
        }
    }));
}
