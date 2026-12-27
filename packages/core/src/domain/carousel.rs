use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::card_color::CardColor;
use super::error::DomainError;
use super::post::{find_write_limit, PostState};

pub const MIN_CARDS: usize = 2;
pub const MAX_CARDS: usize = 6;
pub const MAX_LARGE: usize = 60;
pub const MAX_SMALL: usize = 90;
pub const CAROUSEL_FAILED: &str = "kilat could not make these pictures. Try again.";
const EMPTY_CARD: &str = "Write the large words of each picture.";
const LONG_WORDS: &str = "These words are too long for a picture.";
const WRONG_COUNT: &str = "A carousel has 2 to 6 pictures.";
const WRONG_COLOR: &str = "Choose one of the colors on the page.";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct CardWords {
    pub large: String,
    pub small: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Card {
    pub large: String,
    #[serde(default)]
    pub small: String,
    pub color: String,
    #[serde(default)]
    pub image_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Carousel {
    pub state: PostState,
    #[serde(default)]
    pub problem: Option<String>,
    #[serde(default)]
    pub cards: Vec<Card>,
    #[serde(default)]
    pub turn: usize,
    #[serde(default)]
    pub brand: String,
    #[serde(default)]
    pub colors: Vec<CardColor>,
    pub is_used: bool,
    #[serde(default)]
    pub is_wanted: bool,
    pub started_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

fn find_look(colors: &[CardColor], (place, turn): (usize, usize)) -> String {
    let count = colors.len().max(1);
    let is_back = (turn / count) % 2 == 1;
    let step = if is_back {
        count - place % count
    } else {
        place
    };
    let color = colors.get((step + turn) % count);
    color.map(|color| color.color.clone()).unwrap_or_default()
}

fn build_clean_text(text: &str, max: usize) -> Result<String, DomainError> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() > max {
        return Err(DomainError::InvalidInput(LONG_WORDS.to_string()));
    }
    Ok(text)
}

impl Card {
    fn build_clean(&self, colors: &[CardColor]) -> Result<Self, DomainError> {
        let problem = |text: &str| DomainError::InvalidInput(text.to_string());
        let card = Self {
            large: build_clean_text(&self.large, MAX_LARGE)?,
            small: build_clean_text(&self.small, MAX_SMALL)?,
            ..self.clone()
        };
        if card.large.is_empty() {
            return Err(problem(EMPTY_CARD));
        }
        let mut colors = colors.iter();
        let is_known = colors.any(|color| color.color == card.color);
        is_known.then_some(card).ok_or_else(|| problem(WRONG_COLOR))
    }

    pub fn list_texts(&self) -> [&str; 2] {
        [&self.large, &self.small]
    }
}

impl Carousel {
    pub fn start(
        old: Option<&Self>,
        (brand, colors): (&str, Vec<CardColor>),
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            state: PostState::Writing,
            problem: None,
            cards: old.map(|old| old.cards.clone()).unwrap_or_default(),
            turn: old.map_or(0, |old| old.turn),
            brand: brand.to_string(),
            colors,
            is_used: true,
            is_wanted: old.is_some_and(|old| old.is_wanted),
            started_at: now,
            updated_at: now,
        }
    }

    #[must_use]
    pub fn build_written(&self, words: Vec<CardWords>) -> Self {
        let rows = words.into_iter().enumerate();
        let cards = rows.map(|(place, words)| Card {
            large: words.large,
            small: words.small,
            color: find_look(&self.colors, (place, self.turn)),
            image_key: None,
        });
        Self {
            state: PostState::Ready,
            problem: None,
            cards: cards.collect(),
            updated_at: Utc::now(),
            ..self.clone()
        }
    }

    #[must_use]
    pub fn build_failed(&self) -> Self {
        Self {
            state: if self.cards.is_empty() {
                PostState::Failed
            } else {
                PostState::Ready
            },
            problem: Some(CAROUSEL_FAILED.to_string()),
            ..self.clone()
        }
    }

    #[must_use]
    pub fn build_stopped(&self, problem: &str) -> Self {
        Self {
            state: PostState::Failed,
            problem: Some(problem.to_string()),
            ..self.clone()
        }
    }

    #[must_use]
    pub fn build_current(self, now: DateTime<Utc>) -> Self {
        let is_late = self.started_at < find_write_limit(now);
        if self.state == PostState::Writing && is_late {
            return self.build_failed();
        }
        self
    }

    pub fn build_changed(&self, cards: &[Card]) -> Result<Self, DomainError> {
        if !(MIN_CARDS..=MAX_CARDS).contains(&cards.len()) {
            return Err(DomainError::InvalidInput(WRONG_COUNT.to_string()));
        }
        let cards: Result<Vec<Card>, DomainError> = cards
            .iter()
            .map(|card| card.build_clean(&self.colors))
            .collect();
        Ok(Self {
            cards: cards?,
            problem: None,
            updated_at: Utc::now(),
            ..self.clone()
        })
    }

    #[must_use]
    pub fn build_new_look(&self, colors: Vec<CardColor>) -> Self {
        let turn = self.turn + 1;
        let mut cards = self.cards.clone();
        for (place, card) in cards.iter_mut().enumerate() {
            card.color = find_look(&colors, (place, turn));
        }
        Self {
            cards,
            turn,
            colors,
            updated_at: Utc::now(),
            ..self.clone()
        }
    }

    pub fn is_open(&self) -> bool {
        self.is_used && self.state != PostState::Failed
    }
}

#[cfg(test)]
#[path = "carousel_tests.rs"]
mod tests;
