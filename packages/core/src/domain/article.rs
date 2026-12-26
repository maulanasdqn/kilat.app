use serde::{Deserialize, Serialize};

use super::brand_profile::{format_long_text, format_short_text};
use super::error::DomainError;
use super::post::{Post, PostWords, MAX_LINE};
use super::post_check::replace_part;
use super::post_place::PostPlace;

pub const MAX_ARTICLE: usize = 8_000;
pub const MAX_HEADING: usize = 120;
pub const MAX_PARTS: usize = 8;
pub const FEWEST_PARTS: usize = 3;
pub const FEWEST_LETTERS: usize = 1_200;
const PARAGRAPH: &str = "\n\n";
const EMPTY_ARTICLE: &str = "Write a title and a text.";
const LONG_ARTICLE: &str = "This article is too long. Make it shorter.";
const WRONG_COUNT: &str = "An article has 1 to 8 parts.";
const WRONG_PLACE: &str = "An article goes to your website only.";
pub const ARTICLE_MINUTES: i64 = 8;
const WORDS_PER_MINUTE: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct ArticlePart {
    pub heading: String,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct ArticleWords {
    pub title: String,
    pub parts: Vec<ArticlePart>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct ArticleWork {
    pub headings: Vec<String>,
    pub known_text: String,
}

fn build_blocks(text: &str) -> impl Iterator<Item = &str> {
    let blocks = text.split(PARAGRAPH).map(str::trim);
    blocks.filter(|block| !block.is_empty())
}

impl ArticlePart {
    fn build_clean(&self) -> Self {
        Self {
            heading: format_short_text(&self.heading, MAX_HEADING),
            text: format_long_text(&self.text, usize::MAX),
        }
    }

    fn build_text(&self) -> String {
        let blocks = [self.heading.as_str(), self.text.as_str()];
        let blocks: Vec<&str> = blocks.into_iter().filter(|text| !text.is_empty()).collect();
        blocks.join(PARAGRAPH)
    }
}

impl ArticleWords {
    pub fn build_clean(&self) -> Result<Self, DomainError> {
        let problem = |text: &str| DomainError::InvalidInput(text.to_string());
        let parts = self.parts.iter().map(ArticlePart::build_clean);
        let words = Self {
            title: format_short_text(&self.title, MAX_LINE),
            parts: parts.filter(|part| !part.text.is_empty()).collect(),
        };
        if words.title.is_empty() || words.parts.is_empty() {
            return Err(problem(EMPTY_ARTICLE));
        }
        if words.parts.len() > MAX_PARTS {
            return Err(problem(WRONG_COUNT));
        }
        if words.build_words().text.chars().count() > MAX_ARTICLE {
            return Err(problem(LONG_ARTICLE));
        }
        Ok(words)
    }

    pub fn build_words(&self) -> PostWords {
        let parts: Vec<String> = self.parts.iter().map(ArticlePart::build_text).collect();
        PostWords {
            first_line: self.title.clone(),
            text: parts.join(PARAGRAPH),
            last_line: String::new(),
        }
    }

    pub fn is_whole(&self) -> bool {
        let letters = self.build_words().text.chars().count();
        self.parts.len() >= FEWEST_PARTS && letters >= FEWEST_LETTERS
    }
}

impl ArticleWork {
    pub fn build_from(source: &Post) -> Self {
        let proofs = source.proofs.iter().map(|proof| proof.sentence.as_str());
        let words = source.words.list_parts().into_iter().chain(proofs);
        let words: Vec<&str> = words.filter(|part| !part.is_empty()).collect();
        Self {
            headings: Vec::new(),
            known_text: words.join("\n"),
        }
    }

    #[must_use]
    pub fn build_with(&self, words: &ArticleWords) -> Self {
        let mut headings = self.headings.clone();
        for part in &words.parts {
            if !part.heading.is_empty() && !headings.contains(&part.heading) {
                headings.push(part.heading.clone());
            }
        }
        Self {
            headings,
            ..self.clone()
        }
    }

    fn build_replaced(mut self, old: &str, new: &str) -> Self {
        for heading in &mut self.headings {
            *heading = replace_part(heading, old, new);
        }
        self.headings.retain(|heading| !heading.is_empty());
        self
    }

    fn is_heading(&self, block: &str) -> bool {
        self.headings.iter().any(|heading| heading == block)
    }
}

impl PostWords {
    pub fn count_minutes(&self) -> usize {
        let words = self.list_parts().into_iter();
        let count: usize = words.map(|part| part.split_whitespace().count()).sum();
        count.div_ceil(WORDS_PER_MINUTE).max(1)
    }

    fn list_article_parts(&self, work: &ArticleWork) -> Vec<ArticlePart> {
        let mut parts: Vec<ArticlePart> = Vec::new();
        for block in build_blocks(&self.text) {
            let is_heading = work.is_heading(block);
            if is_heading || parts.is_empty() {
                parts.push(ArticlePart::default());
            }
            let Some(part) = parts.last_mut() else {
                continue;
            };
            if is_heading {
                part.heading = block.to_string();
            } else if part.text.is_empty() {
                part.text = block.to_string();
            } else {
                part.text = format!("{}{PARAGRAPH}{block}", part.text);
            }
        }
        parts
    }

    pub fn build_article(&self, work: &ArticleWork) -> Result<Self, DomainError> {
        let words = ArticleWords {
            title: self.first_line.clone(),
            parts: self.list_article_parts(work),
        };
        Ok(words.build_clean()?.build_words())
    }
}

impl Post {
    pub fn list_article_parts(&self) -> Vec<ArticlePart> {
        let work = self.article.as_ref();
        work.map_or_else(Vec::new, |work| self.words.list_article_parts(work))
    }

    pub fn build_known_words(&self) -> Option<String> {
        let known = self.article.as_ref().map(|work| work.known_text.as_str());
        let parts = [self.idea.as_deref(), known].into_iter().flatten();
        let parts: Vec<&str> = parts.filter(|part| !part.is_empty()).collect();
        (!parts.is_empty()).then(|| parts.join("\n"))
    }

    #[must_use]
    pub fn build_new_sentence(mut self, old: &str, new: &str) -> Self {
        let work = self.article.take();
        self.article = work.map(|work| work.build_replaced(old, new));
        self
    }

    pub fn validate_places(&self, places: &[PostPlace]) -> Result<(), DomainError> {
        let is_open = places.iter().all(|place| *place == PostPlace::Wordpress);
        if self.article.is_some() && !is_open {
            return Err(DomainError::InvalidInput(WRONG_PLACE.to_string()));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "article_tests.rs"]
mod tests;
