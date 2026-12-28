use dioxus::prelude::*;

use crate::api::project_calls::move_card;
use crate::api::project_calls::save_view;
use crate::api::project_types::Board;
use crate::api::project_types::CardTurn;
use crate::api::project_types::Project;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectView;
use crate::ui::toast::use_toasts;
use crate::views::projects::address::find_first_sheet;
use crate::views::projects::card_rows::use_own_email;
use crate::views::projects::card_rows::CardEdit;
use crate::views::projects::filter::BoardFilter;
use crate::views::projects::filter::BoardView;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeskSheet {
    Add(String),
    Card(String),
    Move(String),
    Day(String),
    Pick(String, CardEdit),
    Menu,
    Filter,
    Many,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeskWork {
    changes: u32,
    open_moves: u32,
}

impl DeskWork {
    pub fn should_read(self) -> bool {
        self.changes > 0 && self.open_moves == 0
    }

    fn add_move(&mut self) {
        self.changes += 1;
        self.open_moves += 1;
    }

    fn remove_move(&mut self) {
        self.changes += 1;
        self.open_moves -= 1;
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Desk {
    pub board: Signal<Board>,
    pub sheet: Signal<Option<DeskSheet>>,
    pub dragged: Signal<Option<ProjectCard>>,
    pub work: Signal<DeskWork>,
    filter: Signal<BoardFilter>,
    own_email: Signal<String>,
    on_move: Callback<CardTurn>,
}

impl Desk {
    pub fn build_view(&self) -> BoardView {
        let board = self.board.read();
        let mut people = board.people.iter();
        let own = people.find(|person| person.email == *self.own_email.read());
        let own_id = own.map(|person| person.id.clone());
        BoardView::build(self.filter.read().clone(), &board, own_id)
    }

    pub fn list_shown(&self, status_id: &str) -> (Vec<(usize, ProjectCard)>, usize) {
        let view = self.build_view();
        let cards = self.board.read().list_column(status_id);
        let count = cards.len();
        let cards = cards.into_iter().enumerate();
        let shown = cards.filter(|(_, card)| view.has_card(card));
        let shown: Vec<(usize, ProjectCard)> = shown.collect();
        let count = if view.filter.is_on() {
            count
        } else {
            shown.len()
        };
        (shown, count)
    }

    pub fn has_match(&self) -> bool {
        let view = self.build_view();
        let board = self.board.read();
        !view.filter.is_on() || board.cards.iter().any(|card| view.has_card(card))
    }

    pub fn set_filter(mut self, filter: BoardFilter) {
        let view = self.filter.peek().view;
        self.filter.set(BoardFilter { view, ..filter });
    }

    pub fn get_view(&self) -> ProjectView {
        let chosen = self.filter.read().view;
        chosen.unwrap_or_else(|| self.board.read().view)
    }

    pub fn set_view(mut self, view: ProjectView) {
        self.filter.write().view = Some(view);
        let id = self.board.peek().project.id.clone();
        spawn(async move {
            let _ = save_view(&id, view).await;
        });
    }

    pub fn build_address(&self) -> BoardFilter {
        let mut filter = self.filter.read().clone();
        filter.view = filter.view.or_else(|| {
            let view = self.board.peek().view;
            (view == ProjectView::List).then_some(view)
        });
        if let Some(DeskSheet::Card(id)) = self.sheet.read().as_ref() {
            let board = self.board.peek();
            filter.card = board.find_card(id).map(|card| card.number);
        }
        filter
    }

    pub fn show_hidden(self, id: String) {
        if self.filter.try_peek().is_ok() {
            self.set_filter(BoardFilter::default());
            self.open(DeskSheet::Card(id));
        }
    }

    pub fn get_project(&self) -> Project {
        self.board.read().project.clone()
    }

    pub fn save_card(mut self, card: ProjectCard) {
        self.board.write().save_card(card);
        self.work.write().changes += 1;
    }

    pub fn remove_card(mut self, id: &str) {
        let is_other = |card: &ProjectCard| card.id != id && card.main_id.as_deref() != Some(id);
        self.board.write().cards.retain(is_other);
        self.work.write().changes += 1;
    }

    pub fn save_project(mut self, project: Project) {
        self.board.write().project = project;
        self.work.write().changes += 1;
    }

    pub fn has_open_move(&self) -> bool {
        self.work.peek().open_moves > 0 || self.dragged.peek().is_some()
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

fn use_card_move(mut board: Signal<Board>, mut work: Signal<DeskWork>) -> Callback<CardTurn> {
    let toasts = use_toasts();
    use_callback(move |turn: CardTurn| {
        let old = board.peek().clone();
        board.write().move_card(&turn);
        work.write().add_move();
        spawn(async move {
            match move_card(&old.project.id, &turn).await {
                Ok(card) => board.write().save_card(card),
                Err(error) => {
                    board.set(old);
                    toasts.show_error(&error, || {});
                }
            }
            work.write().remove_move();
        });
    })
}

pub fn install_desk(first: Board, filter: BoardFilter) -> Desk {
    let first_sheet = find_first_sheet(&first, filter.card);
    let own_email = use_own_email();
    let own_email = use_signal(|| own_email);
    let filter = use_signal(|| BoardFilter {
        card: None,
        ..filter
    });
    let board = use_signal(|| first);
    let sheet = use_signal(|| first_sheet);
    let dragged = use_signal(|| None);
    let work = use_signal(DeskWork::default);
    let on_move = use_card_move(board, work);
    use_context_provider(|| Desk {
        board,
        sheet,
        dragged,
        work,
        filter,
        own_email,
        on_move,
    })
}

pub fn use_desk() -> Desk {
    use_context::<Desk>()
}
