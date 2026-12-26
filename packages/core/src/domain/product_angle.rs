use serde::Serialize;

use super::marketing::Product;
use super::week_idea::{IdeaReason, IdeaSources, WeekIdea};

const ANGLES: [ProductAngle; 4] = [
    ProductAngle::Reason,
    ProductAngle::Use,
    ProductAngle::Question,
    ProductAngle::Detail,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProductAngle {
    Reason,
    Use,
    Question,
    Detail,
    Gift,
}

impl Product {
    pub fn has_picture(&self) -> bool {
        let key = self.image_key.as_deref().unwrap_or_default();
        let url = self.details.image_url.as_deref().unwrap_or_default();
        !key.is_empty() || !url.is_empty()
    }

    fn is_gift(&self) -> bool {
        let details = &self.details;
        let text = details.description.as_deref().unwrap_or_default();
        let text = format!("{} {text}", details.title).to_lowercase();
        has_gift_word(&text)
    }
}

impl IdeaSources {
    pub(super) fn list_by_picture(&self) -> Vec<&Product> {
        let mut products: Vec<&Product> = self.products.iter().collect();
        products.sort_by_key(|product| !product.has_picture());
        products
    }

    fn is_gift_idea(&self, idea: &WeekIdea) -> bool {
        let mut products = self.products.iter();
        let product = products.find(|product| Some(product.id) == idea.product_id);
        product.is_some_and(Product::is_gift)
    }

    pub(super) fn set_angles(&self, ideas: &mut [WeekIdea]) {
        let gift = ideas.iter().position(|idea| {
            let is_quiet = matches!(idea.reason, IdeaReason::QuietProduct { .. });
            is_quiet && self.is_gift_idea(idea)
        });
        let mut angles = ANGLES.into_iter().cycle();
        for (position, idea) in ideas.iter_mut().enumerate() {
            let IdeaReason::QuietProduct { angle, .. } = &mut idea.reason else {
                continue;
            };
            *angle = if gift == Some(position) {
                ProductAngle::Gift
            } else {
                angles.next().unwrap_or(ProductAngle::Reason)
            };
        }
    }
}

#[cfg(test)]
#[path = "product_angle_tests.rs"]
mod tests;
