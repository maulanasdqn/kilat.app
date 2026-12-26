use serde::{Deserialize, Serialize};

use super::marketing::Product;

pub(super) const ANGLES: [ProductAngle; 7] = [
    ProductAngle::Reason,
    ProductAngle::Use,
    ProductAngle::Question,
    ProductAngle::Detail,
    ProductAngle::Person,
    ProductAngle::Moment,
    ProductAngle::Start,
];
const GIFT_STARTS: [&str; 5] = ["geschenk", "cadeau", "regalo", "presente", "prezent"];
const ENGLISH_GIFTS: [&str; 2] = ["gift", "gifts"];
const GERMAN_WORDS: [&str; 12] = [
    "und", "der", "das", "kein", "keine", "ohne", "ist", "mit", "für", "ein", "eine", "von",
];

fn has_gift_word(text: &str) -> bool {
    let list = || text.split(|letter: char| !letter.is_alphanumeric());
    let is_german = list().any(|word| GERMAN_WORDS.contains(&word));
    list().any(|word| {
        let is_english = !is_german && ENGLISH_GIFTS.contains(&word);
        is_english || GIFT_STARTS.iter().any(|start| word.starts_with(start))
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProductAngle {
    Reason,
    Use,
    Question,
    Detail,
    Person,
    Moment,
    Start,
    Gift,
}

impl ProductAngle {
    pub(super) fn build_key(self, start: &str) -> String {
        match self {
            Self::Reason => start.to_string(),
            angle => format!("{start}:{}", format!("{angle:?}").to_lowercase()),
        }
    }
}

impl Product {
    pub fn has_picture(&self) -> bool {
        let key = self.image_key.as_deref().unwrap_or_default();
        let url = self.details.image_url.as_deref().unwrap_or_default();
        !key.is_empty() || !url.is_empty()
    }

    pub(super) fn is_gift(&self) -> bool {
        let details = &self.details;
        let text = details.description.as_deref().unwrap_or_default();
        let text = format!("{} {text}", details.title).to_lowercase();
        has_gift_word(&text)
    }
}

#[cfg(test)]
#[path = "product_angle_tests.rs"]
mod tests;
