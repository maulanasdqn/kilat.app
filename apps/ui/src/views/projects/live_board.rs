use dioxus::core::Task;
use dioxus::prelude::*;

use crate::api::project_calls::load_board;
use crate::api::project_calls::load_card;
use crate::browser::wait_for_look;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::projects::desk::Desk;
use crate::views::projects::desk::DeskSheet;

const READ_MILLIS: u32 = 15_000;

fn find_open_card(desk: Desk) -> Option<String> {
    match desk.sheet.peek().as_ref() {
        Some(
            DeskSheet::Card(id) | DeskSheet::Move(id) | DeskSheet::Day(id) | DeskSheet::Pick(id, _),
        ) => Some(id.clone()),
        _ => None,
    }
}

fn close_lost_card(desk: Desk, toasts: Toasts, title: Option<String>) {
    desk.close();
    if let Some(title) = title {
        toasts.show(
            IconName::CircleAlert,
            format!("Somebody deleted \"{title}\""),
        );
    }
}

async fn read_board_again(desk: Desk, toasts: Toasts) {
    let mut board = desk.board;
    let project_id = board.peek().project.id.clone();
    let Ok(mut new) = load_board(project_id.clone()).await else {
        return;
    };
    new.copy_texts(&board.peek());
    let open_id = find_open_card(desk);
    let is_lost = open_id
        .as_ref()
        .is_some_and(|id| new.find_card(id).is_none());
    if let Some(id) = open_id.as_ref().filter(|_| !is_lost) {
        if let Ok(card) = load_card(&project_id, id).await {
            new.save_card(card);
        }
    }
    if desk.has_open_move() || *board.peek() == new {
        return;
    }
    let old = open_id.filter(|_| is_lost);
    let title = old.and_then(|id| board.peek().find_card(&id).map(|card| card.title.clone()));
    board.set(new);
    if is_lost {
        close_lost_card(desk, toasts, title);
    }
}

pub fn use_live_board(desk: Desk) {
    let toasts = use_toasts();
    let mut task = use_signal(|| None::<Task>);
    use_effect(move || {
        let should_read = (desk.work)().should_read();
        let new = spawn(async move {
            if should_read {
                read_board_again(desk, toasts).await;
            }
            loop {
                wait_for_look(READ_MILLIS).await;
                read_board_again(desk, toasts).await;
            }
        });
        if let Some(old) = task.replace(Some(new)) {
            old.cancel();
        }
    });
}
