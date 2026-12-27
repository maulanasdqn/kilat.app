use dioxus::prelude::*;

use crate::api::project_calls::move_card;
use crate::api::project_types::Board;
use crate::api::project_types::CardTurn;
use crate::api::project_types::Project;
use crate::api::project_types::ProjectCard;
use crate::ui::toast::use_toasts;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeskSheet {
    Add(String),
    Card(String),
    Move(String),
    Menu,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Desk {
    pub board: Signal<Board>,
    pub sheet: Signal<Option<DeskSheet>>,
    on_move: Callback<CardTurn>,
}

impl Desk {
    pub fn get_project(&self) -> Project {
        self.board.read().project.clone()
    }

    pub fn save_card(mut self, card: ProjectCard) {
        self.board.write().save_card(card);
    }

    pub fn remove_card(mut self, id: &str) {
        self.board.write().cards.retain(|card| card.id != id);
    }

    pub fn save_project(mut self, project: Project) {
        self.board.write().project = project;
    }

    pub fn move_card(self, turn: CardTurn) {
        self.on_move.call(turn);
    }

    pub fn open(mut self, sheet: DeskSheet) {
        self.sheet.set(Some(sheet));
    }

    pub fn close(mut self) {
        self.sheet.set(None);
    }
}

pub fn install_desk(first: Board) -> Desk {
    let mut board = use_signal(|| first);
    let sheet = use_signal(|| None);
    let toasts = use_toasts();
    let on_move = use_callback(move |turn: CardTurn| {
        let old = board.peek().clone();
        board.write().move_card(&turn);
        spawn(async move {
            match move_card(&old.project.id, &turn).await {
                Ok(card) => board.write().save_card(card),
                Err(error) => {
                    board.set(old);
                    toasts.show_error(&error, || {});
                }
            }
        });
    });
    use_context_provider(|| Desk {
        board,
        sheet,
        on_move,
    })
}

pub fn use_desk() -> Desk {
    use_context::<Desk>()
}
