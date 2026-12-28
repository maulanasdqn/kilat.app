use std::collections::HashSet;
use std::fmt;

use crate::api::project_types::Board;
use crate::api::project_types::CardPriority;
use crate::api::project_types::Project;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectView;
use crate::views::list_query::decode_query_value;
use crate::views::list_query::encode_for_router;
use crate::views::paged_list::encode_query_value;
use crate::views::projects::plan_time::find_time;
use crate::views::projects::plan_time::has_time;
use crate::views::projects::plan_time::PlanTime;
use crate::views::projects::view_switch::find_view;
use crate::views::projects::view_switch::get_view_key;
use crate::views::projects::words::format_number;
use crate::views::projects::words::format_priority;
use crate::views::projects::words::PRIORITIES;

pub const EMPTY_LABEL: &str = "none";
const SEARCH_KEY: &str = "q";
const PERSON_KEY: &str = "person";
const LABEL_KEY: &str = "label";
const PRIORITY_KEY: &str = "priority";
const TIME_KEY: &str = "day";
const VIEW_KEY: &str = "view";
const CARD_KEY: &str = "card";
const MINE: &str = "mine";
const NOBODY: &str = "nobody";
const SPLIT: char = '.';

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PersonFilter {
    #[default]
    Everyone,
    Mine,
    Nobody,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoardFilter {
    pub search: String,
    pub person: PersonFilter,
    pub label_ids: Vec<String>,
    pub priorities: Vec<CardPriority>,
    pub times: Vec<PlanTime>,
    pub view: Option<ProjectView>,
    pub card: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardView {
    pub filter: BoardFilter,
    project: Project,
    people: Vec<String>,
    own_id: Option<String>,
    hidden: HashSet<String>,
}

fn add_or_remove<T: PartialEq>(list: &mut Vec<T>, value: T) {
    match list.iter().position(|one| *one == value) {
        Some(place) => {
            list.remove(place);
        }
        None => list.push(value),
    }
}

fn find_priority(name: &str) -> Option<CardPriority> {
    let mut priorities = PRIORITIES.into_iter();
    priorities.find(|priority| format_priority(*priority).eq_ignore_ascii_case(name))
}

impl BoardFilter {
    pub fn is_on(&self) -> bool {
        self.count_groups() > 0 || !self.search.trim().is_empty()
    }

    pub fn count_groups(&self) -> usize {
        let groups = [
            self.person != PersonFilter::Everyone,
            !self.label_ids.is_empty(),
            !self.priorities.is_empty(),
            !self.times.is_empty(),
        ];
        groups.into_iter().filter(|is_on| *is_on).count()
    }

    pub fn set_label(&mut self, id: String) {
        add_or_remove(&mut self.label_ids, id);
    }

    pub fn set_priority(&mut self, priority: CardPriority) {
        add_or_remove(&mut self.priorities, priority);
    }

    pub fn set_time(&mut self, time: PlanTime) {
        add_or_remove(&mut self.times, time);
    }
}

impl BoardView {
    pub fn build(mut filter: BoardFilter, board: &Board, own_id: Option<String>) -> Self {
        let project = board.project.clone();
        let is_known = |id: &String| project.labels.iter().any(|label| label.id == *id);
        filter
            .label_ids
            .retain(|id| id == EMPTY_LABEL || is_known(id));
        filter.view = None;
        let people = board.people.iter().map(|person| person.id.clone());
        let hidden = board.list_hidden(filter.is_on());
        Self {
            filter,
            project,
            people: people.collect(),
            own_id,
            hidden,
        }
    }

    fn has_words(&self, card: &ProjectCard) -> bool {
        let wanted = self.filter.search.trim().to_lowercase();
        let number = format_number(&self.project, card);
        let texts = [&card.title, &number, &card.contact, &card.email];
        let mut texts = texts.into_iter().map(|text| text.to_lowercase());
        texts.any(|text| text.contains(&wanted))
    }

    fn has_person(&self, card: &ProjectCard) -> bool {
        match self.filter.person {
            PersonFilter::Everyone => true,
            PersonFilter::Mine => card.person_id.is_some() && card.person_id == self.own_id,
            PersonFilter::Nobody => {
                let person = card.person_id.as_ref();
                !person.is_some_and(|id| self.people.contains(id))
            }
        }
    }

    fn has_label(&self, card: &ProjectCard) -> bool {
        let wanted = &self.filter.label_ids;
        let is_wanted = |id: &String| wanted.contains(id);
        let is_empty = card.label_ids.is_empty() && is_wanted(&EMPTY_LABEL.to_string());
        wanted.is_empty() || is_empty || card.label_ids.iter().any(is_wanted)
    }

    pub fn has_card(&self, card: &ProjectCard) -> bool {
        if self.hidden.contains(&card.id) {
            return false;
        }
        let priorities = &self.filter.priorities;
        let has_priority = priorities.is_empty() || priorities.contains(&card.priority);
        let has_group = has_priority && self.has_person(card) && self.has_label(card);
        has_group && has_time(&self.filter.times, &self.project, card) && self.has_words(card)
    }

    pub fn count_shown(&self, cards: &[ProjectCard]) -> (usize, i64) {
        let shown = cards.iter().filter(|card| self.has_card(card));
        let shown: Vec<i64> = shown.map(|card| card.value.unwrap_or_default()).collect();
        (shown.len(), shown.iter().sum())
    }
}

impl From<&str> for BoardFilter {
    fn from(text: &str) -> Self {
        let mut filter = Self::default();
        for (key, raw) in text.split('&').filter_map(|pair| pair.split_once('=')) {
            let value = decode_query_value(raw);
            let parts = || value.split(SPLIT).filter(|part| !part.is_empty());
            match key {
                SEARCH_KEY => filter.search.clone_from(&value),
                PERSON_KEY if value == MINE => filter.person = PersonFilter::Mine,
                PERSON_KEY if value == NOBODY => filter.person = PersonFilter::Nobody,
                LABEL_KEY => filter.label_ids = parts().map(str::to_string).collect(),
                TIME_KEY => filter.times = parts().filter_map(find_time).collect(),
                VIEW_KEY => filter.view = find_view(&value),
                CARD_KEY => filter.card = value.parse().ok(),
                PRIORITY_KEY => filter.priorities = parts().filter_map(find_priority).collect(),
                _ => {}
            }
        }
        filter
    }
}

impl fmt::Display for BoardFilter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let person = match self.person {
            PersonFilter::Everyone => "",
            PersonFilter::Mine => MINE,
            PersonFilter::Nobody => NOBODY,
        };
        let priorities = self.priorities.iter();
        let priorities = priorities.map(|priority| format_priority(*priority).to_lowercase());
        let priorities: Vec<String> = priorities.collect();
        let times: Vec<&str> = self.times.iter().map(|time| time.get_key()).collect();
        let view = self.view.map(get_view_key);
        let card = self.card.map(|number| number.to_string());
        let split = SPLIT.to_string();
        let parts = [
            (SEARCH_KEY, self.search.trim().to_string()),
            (PERSON_KEY, person.to_string()),
            (LABEL_KEY, self.label_ids.join(&split)),
            (PRIORITY_KEY, priorities.join(&split)),
            (TIME_KEY, times.join(&split)),
            (VIEW_KEY, view.unwrap_or_default().to_string()),
            (CARD_KEY, card.unwrap_or_default()),
        ];
        let parts = parts.into_iter().filter(|(_, value)| !value.is_empty());
        let parts = parts.map(|(key, value)| format!("{key}={}", encode_query_value(&value)));
        let text = parts.collect::<Vec<_>>().join("&");
        formatter.write_str(&encode_for_router(&text))
    }
}

#[cfg(test)]
#[path = "filter_tests.rs"]
mod tests;
