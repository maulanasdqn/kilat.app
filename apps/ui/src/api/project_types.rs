use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectTemplate {
    Sales,
    Development,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusType {
    Waiting,
    Active,
    Done,
    Closed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectView {
    #[default]
    Board,
    List,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartColor {
    #[default]
    Gray,
    Blue,
    Purple,
    Yellow,
    Red,
    Green,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardPriority {
    Urgent,
    High,
    Medium,
    Low,
    #[default]
    None,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ProjectStatus {
    pub id: String,
    pub name: String,
    pub color: PartColor,
    pub status_type: StatusType,
    pub is_fixed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ProjectLabel {
    pub id: String,
    pub name: String,
    pub color: PartColor,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub template: ProjectTemplate,
    pub currency: String,
    pub statuses: Vec<ProjectStatus>,
    pub labels: Vec<ProjectLabel>,
    pub archived_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ProjectRow {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub template: ProjectTemplate,
    pub currency: String,
    pub open_count: usize,
    pub open_value: i64,
    pub archived_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ProjectCard {
    pub id: String,
    pub number: i64,
    pub status_id: String,
    pub place: i64,
    pub title: String,
    pub text: String,
    pub priority: CardPriority,
    pub label_ids: Vec<String>,
    pub person_id: Option<String>,
    pub contact: String,
    pub email: String,
    pub value: Option<i64>,
    pub day: Option<String>,
    pub moved_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ProjectPerson {
    pub id: String,
    pub email: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Board {
    pub project: Project,
    pub cards: Vec<ProjectCard>,
    pub people: Vec<ProjectPerson>,
    #[serde(default)]
    pub view: ProjectView,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProjectDraft {
    pub name: String,
    pub short_name: String,
    pub template: ProjectTemplate,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PartDraft {
    pub name: String,
    pub color: PartColor,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CardTurn {
    #[serde(skip)]
    pub card_id: String,
    pub status_id: String,
    pub place: usize,
}

impl StatusType {
    pub fn is_open(self) -> bool {
        matches!(self, Self::Waiting | Self::Active)
    }
}

impl Project {
    pub fn find_status(&self, id: &str) -> Option<&ProjectStatus> {
        self.statuses.iter().find(|status| status.id == id)
    }

    pub fn list_labels(&self, card: &ProjectCard) -> Vec<ProjectLabel> {
        let labels = self.labels.iter();
        let labels = labels.filter(|label| card.label_ids.contains(&label.id));
        labels.cloned().collect()
    }
}

impl Board {
    pub fn list_column(&self, status_id: &str) -> Vec<ProjectCard> {
        let cards = self.cards.iter().filter(|card| card.status_id == status_id);
        let mut cards: Vec<ProjectCard> = cards.cloned().collect();
        cards.sort_by_key(|card| card.place);
        cards
    }

    pub fn find_card(&self, id: &str) -> Option<&ProjectCard> {
        self.cards.iter().find(|card| card.id == id)
    }

    pub fn count_open(&self) -> (usize, i64) {
        let is_open = |card: &&ProjectCard| {
            let status = self.project.find_status(&card.status_id);
            status.is_some_and(|status| status.status_type.is_open())
        };
        let open: Vec<&ProjectCard> = self.cards.iter().filter(is_open).collect();
        (open.len(), open.iter().filter_map(|card| card.value).sum())
    }

    pub fn save_card(&mut self, card: ProjectCard) {
        match self.cards.iter_mut().find(|row| row.id == card.id) {
            Some(row) => *row = card,
            None => self.cards.push(card),
        }
    }

    pub fn copy_texts(&mut self, old: &Self) {
        for card in old.cards.iter().filter(|card| !card.text.is_empty()) {
            if let Some(row) = self.cards.iter_mut().find(|row| row.id == card.id) {
                row.text.clone_from(&card.text);
            }
        }
    }

    pub fn move_card(&mut self, turn: &CardTurn) {
        let mut ids: Vec<String> = self
            .list_column(&turn.status_id)
            .into_iter()
            .map(|card| card.id)
            .filter(|id| *id != turn.card_id)
            .collect();
        ids.insert(turn.place.min(ids.len()), turn.card_id.clone());
        for card in &mut self.cards {
            let Some(place) = ids.iter().position(|id| *id == card.id) else {
                continue;
            };
            card.status_id.clone_from(&turn.status_id);
            card.place = i64::try_from(place).unwrap_or(i64::MAX);
        }
    }
}

#[cfg(test)]
#[path = "project_types_tests.rs"]
mod tests;
