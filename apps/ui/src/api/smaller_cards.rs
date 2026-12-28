use std::collections::HashSet;

use crate::api::project_types::Board;
use crate::api::project_types::CardTurn;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::StatusType;

pub const MOST_SMALLER: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmallerSum {
    pub done: usize,
    pub all: usize,
}

impl Board {
    pub fn is_open(&self, card: &ProjectCard) -> bool {
        let status = self.project.find_status(&card.status_id);
        status.is_some_and(|status| status.status_type.is_open())
    }

    pub fn find_main(&self, card: &ProjectCard) -> Option<&ProjectCard> {
        self.find_card(card.main_id.as_ref()?)
    }

    pub fn list_hidden(&self, is_filtered: bool) -> HashSet<String> {
        if is_filtered {
            return HashSet::new();
        }
        let cards = self.cards.iter();
        let cards = cards.filter(|card| self.find_main(card).is_some());
        cards.map(|card| card.id.clone()).collect()
    }

    pub fn list_smaller(&self, id: &str) -> Vec<ProjectCard> {
        let cards = self.cards.iter();
        let cards = cards.filter(|card| card.main_id.as_deref() == Some(id));
        let mut cards: Vec<ProjectCard> = cards.cloned().collect();
        cards.sort_by_key(|card| card.number);
        cards
    }

    pub fn count_smaller(&self, id: &str) -> Option<SmallerSum> {
        let cards = self.list_smaller(id);
        let done = cards.iter().filter(|card| !self.is_open(card)).count();
        (!cards.is_empty()).then_some(SmallerSum {
            done,
            all: cards.len(),
        })
    }

    pub fn count_open(&self) -> (usize, i64) {
        let is_shown = |card: &&ProjectCard| self.is_open(card) && self.find_main(card).is_none();
        let open: Vec<&ProjectCard> = self.cards.iter().filter(is_shown).collect();
        (open.len(), open.iter().filter_map(|card| card.value).sum())
    }

    pub fn find_circle_turn(&self, card: &ProjectCard) -> Option<CardTurn> {
        let mut statuses = self.project.statuses.iter();
        let found = if self.is_open(card) {
            statuses.find(|status| status.status_type == StatusType::Done)
        } else {
            let old = card.old_status_id.as_ref();
            let old = old.and_then(|id| self.project.find_status(id));
            old.filter(|status| status.status_type.is_open())
                .or_else(|| statuses.find(|status| status.status_type.is_open()))
        };
        Some(CardTurn {
            card_id: card.id.clone(),
            status_id: found?.id.clone(),
            place: 0,
        })
    }
}

#[cfg(test)]
#[path = "smaller_cards_tests.rs"]
mod tests;
