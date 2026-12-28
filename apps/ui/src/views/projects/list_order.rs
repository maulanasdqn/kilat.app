use std::cmp::Ordering;

use crate::api::project_types::Project;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectPerson;
use crate::views::projects::words::PRIORITIES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListColumn {
    Number,
    Title,
    Label,
    Priority,
    Value,
    Day,
    Person,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListOrder {
    pub column: ListColumn,
    pub is_down: bool,
}

#[derive(Clone, Copy)]
pub struct ListTeam<'a> {
    pub project: &'a Project,
    pub people: &'a [ProjectPerson],
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum SortKey {
    Number(i64),
    Text(String),
}

impl Default for ListOrder {
    fn default() -> Self {
        Self {
            column: ListColumn::Day,
            is_down: false,
        }
    }
}

impl ListOrder {
    pub fn build_next(self, column: ListColumn) -> Self {
        let is_down = self.column == column && !self.is_down;
        Self { column, is_down }
    }

    pub fn sort_cards(self, cards: Vec<ProjectCard>, team: ListTeam) -> Vec<ProjectCard> {
        let rows = cards.into_iter();
        let rows = rows.map(|card| (build_key(self.column, &card, team), card));
        let mut rows: Vec<(Option<SortKey>, ProjectCard)> = rows.collect();
        rows.sort_by(|(one, _), (two, _)| self.compare_keys(one.as_ref(), two.as_ref()));
        rows.into_iter().map(|(_, card)| card).collect()
    }

    fn compare_keys(self, one: Option<&SortKey>, two: Option<&SortKey>) -> Ordering {
        match (one, two) {
            (Some(one), Some(two)) if self.is_down => two.cmp(one),
            (Some(one), Some(two)) => one.cmp(two),
            (one, two) => two.is_some().cmp(&one.is_some()),
        }
    }
}

fn build_key(column: ListColumn, card: &ProjectCard, team: ListTeam) -> Option<SortKey> {
    let text = |text: &str| SortKey::Text(text.to_lowercase());
    match column {
        ListColumn::Number => Some(SortKey::Number(card.number)),
        ListColumn::Title => Some(text(&card.title)),
        ListColumn::Label => {
            let labels = team.project.list_labels(card);
            labels.first().map(|label| text(&label.name))
        }
        ListColumn::Priority => {
            let place = PRIORITIES.iter().position(|one| *one == card.priority)?;
            let place = (place + 1 < PRIORITIES.len()).then_some(place)?;
            i64::try_from(place).ok().map(SortKey::Number)
        }
        ListColumn::Value => card.value.map(SortKey::Number),
        ListColumn::Day => card.day.as_deref().map(text),
        ListColumn::Person => {
            let id = card.person_id.as_ref()?;
            let person = team.people.iter().find(|person| person.id == *id);
            person.map(|person| text(&person.email))
        }
    }
}

#[cfg(test)]
#[path = "list_order_tests.rs"]
mod tests;
