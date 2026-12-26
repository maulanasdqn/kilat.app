use serde::{Deserialize, Serialize};

use super::brand_profile::{format_short_text, BrandDetails};
use super::post::PostProduct;
use super::post_picture::PostPicture;

pub const MAX_SUBJECT_PICTURES: usize = 6;
const MAX_TEXT: usize = 200;
const ARTICLES: [&str; 3] = ["A", "An", "The"];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct SubjectWords {
    pub text: String,
    pub price: String,
    pub example: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct BrandSubject {
    #[serde(flatten)]
    pub words: SubjectWords,
    pub pictures: Vec<String>,
    pub site_pictures: Vec<PostPicture>,
    pub website: String,
}

fn format_offer(offer: &str) -> String {
    let offer = offer.trim().trim_end_matches('.');
    match offer.split_once(' ') {
        Some((first, rest)) if ARTICLES.contains(&first) => {
            format!("{} {rest}", first.to_lowercase())
        }
        _ => offer.to_string(),
    }
}

impl BrandDetails {
    fn build_subject_text(&self) -> String {
        let (name, offer) = (self.name.trim(), self.offer.trim());
        let has_name = offer.to_lowercase().contains(&name.to_lowercase());
        let text = if has_name || offer.is_empty() {
            offer.to_string()
        } else {
            format!("{name}, {}", format_offer(offer))
        };
        format_short_text(&text, MAX_TEXT)
    }
}

impl BrandSubject {
    #[must_use]
    pub fn build_shown(self, details: &BrandDetails) -> Self {
        let mut words = self.words;
        if words.text.is_empty() {
            words.text = details.build_subject_text();
        }
        if words.example.is_empty() && !details.name.is_empty() {
            words.example = format!("What is new at {}", details.name);
        }
        let website = details.website.clone().unwrap_or_default();
        Self {
            words,
            website,
            ..self
        }
    }

    pub fn find_site_link(&self, key: &str) -> Option<&str> {
        let mut rows = self.site_pictures.iter();
        let found = rows.find(|row| row.image_key == key)?;
        found.image_url.as_deref()
    }

    pub fn build_product(&self) -> Option<PostProduct> {
        let image_key = self.pictures.first().cloned()?;
        let title = self.words.text.clone();
        (!title.is_empty()).then(|| PostProduct {
            title,
            description: self.words.format_price(),
            image_key: Some(image_key),
            ..PostProduct::default()
        })
    }
}

impl SubjectWords {
    pub fn format_price(&self) -> String {
        if self.price.is_empty() {
            return String::new();
        }
        format!("Price: {}", self.price)
    }
}

#[cfg(test)]
#[path = "brand_subject_tests.rs"]
mod tests;
