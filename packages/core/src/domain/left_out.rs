use serde::Serialize;

use super::brand_profile::format_short_text;
use super::carousel::{Card, CardWords};
use super::error::DomainError;
use super::port::Result;
use super::post::{Post, PostChange, PostWords};
use super::post_check::{list_words, replace_part, split_sentences};
use super::post_port::WriteRequest;
use super::product_type::build_word;

pub const MOST_PARTS: usize = 20;
const LONGEST_PART: usize = 60;
const TOO_MANY: &str = "Write 20 words or topics at most.";

fn list_keys(text: &str) -> Vec<String> {
    list_words(text)
        .iter()
        .map(|word| build_word(word))
        .collect()
}

fn has_part(text: &[String], part: &str) -> bool {
    let part = list_keys(part);
    !part.is_empty() && text.windows(part.len()).any(|run| run == part)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum WordLine {
    FirstLine,
    Text,
    LastLine,
}

pub fn find_left_out(text: &str, left_out: &[String]) -> Vec<String> {
    let text = list_keys(text);
    let found = left_out.iter().filter(|part| has_part(&text, part));
    found.cloned().collect()
}

pub fn build_left_out(parts: &[String]) -> Vec<String> {
    let parts = parts.iter().flat_map(|part| part.split([',', ';', '\n']));
    let mut kept: Vec<String> = Vec::new();
    for part in parts.map(|part| format_short_text(part, LONGEST_PART)) {
        let key = list_keys(&part);
        let is_known = kept.iter().any(|other| list_keys(other) == key);
        if !key.is_empty() && !is_known {
            kept.push(part);
        }
    }
    kept
}

pub fn validate_left_out(parts: &[String]) -> Result<()> {
    if parts.len() > MOST_PARTS {
        return Err(DomainError::InvalidInput(TOO_MANY.to_string()));
    }
    Ok(())
}

pub fn join_card_texts(cards: &[Card]) -> String {
    let texts: Vec<&str> = cards.iter().flat_map(Card::list_texts).collect();
    texts.join("\n")
}

fn has_left_out(text: &str, left_out: &[String]) -> bool {
    !find_left_out(text, left_out).is_empty()
}

fn replace_wrong_lines((old, new): (&str, &str), wrong: &[String]) -> Option<String> {
    if new.is_empty() || !has_left_out(old, wrong) {
        return Some(old.to_string());
    }
    let (old_lines, new_lines) = (split_sentences(old), split_sentences(new));
    let pairs = old_lines.iter().zip(&new_lines);
    let pairs: Vec<_> = pairs
        .filter(|(line, _)| has_left_out(line, wrong))
        .collect();
    if old_lines.len() != new_lines.len() {
        return None;
    }
    if pairs.is_empty() {
        return Some(new.to_string());
    }
    let changed = pairs.iter().fold(old.to_string(), |text, (line, other)| {
        replace_part(&text, line, other)
    });
    Some(changed)
}

impl PostWords {
    pub fn list_left_lines(&self, left_out: &[String]) -> Vec<WordLine> {
        let lines = [WordLine::FirstLine, WordLine::Text, WordLine::LastLine];
        let lines = lines.into_iter().zip(self.list_parts());
        let lines = lines.filter(|(_, part)| has_left_out(part, left_out));
        lines.map(|(line, _)| line).collect()
    }

    pub fn replace_lines(&self, new: &Self, wrong: &[String]) -> Option<Self> {
        let build = |old: &str, new: &str| replace_wrong_lines((old, new), wrong);
        Some(Self {
            first_line: build(&self.first_line, &new.first_line)?,
            text: build(&self.text, &new.text)?,
            last_line: build(&self.last_line, &new.last_line)?,
        })
    }
}

impl Post {
    #[must_use]
    pub fn build_with_kept(mut self, words: Vec<String>) -> Self {
        for word in words {
            if !self.kept_words.contains(&word) {
                self.kept_words.push(word);
            }
        }
        self
    }

    pub fn list_open_parts(&self, left_out: &[String]) -> Vec<String> {
        let parts = left_out
            .iter()
            .filter(|part| !self.kept_words.contains(part));
        parts.cloned().collect()
    }

    #[must_use]
    pub fn build_with_own(self, (old, new): (&str, &str), left_out: &[String]) -> Self {
        let mut found = find_left_out(new, left_out);
        found.retain(|part| !has_left_out(old, std::slice::from_ref(part)));
        self.build_with_kept(found)
    }
}

impl WriteRequest {
    pub fn is_line_change(&self) -> bool {
        let change = self.change.as_ref();
        change.is_some_and(|(change, _)| change.change == PostChange::Line)
    }

    pub fn find_wished_words(&self, words: &PostWords) -> Vec<String> {
        let text = words.list_parts().join("\n");
        let wrong = self.find_left_out(&text);
        let mut found = find_left_out(&text, &self.left_out);
        found.retain(|part| !wrong.contains(part));
        found
    }

    fn build_open_text(&self) -> String {
        let change = self.change.as_ref();
        let wish = change.and_then(|(change, _)| change.wish.as_deref());
        let parts = [
            &self.facts.brand,
            &self.facts.product,
            wish.unwrap_or_default(),
            self.facts.words_of_the_owner.as_deref().unwrap_or_default(),
            self.question.as_deref().unwrap_or_default(),
        ];
        parts.join("\n")
    }

    pub fn find_left_out(&self, text: &str) -> Vec<String> {
        let open = find_left_out(&self.build_open_text(), &self.left_out);
        let mut found = find_left_out(text, &self.left_out);
        found.retain(|part| !open.contains(part));
        found
    }

    pub fn find_wrong_cards(&self, words: &PostWords, cards: &[CardWords]) -> Vec<String> {
        let known = find_left_out(&words.list_parts().join("\n"), &self.left_out);
        let texts = cards
            .iter()
            .flat_map(|card| [card.large.as_str(), &card.small]);
        let texts: Vec<&str> = texts.collect();
        let mut found = self.find_left_out(&texts.join("\n"));
        found.retain(|part| !known.contains(part));
        found
    }

    pub fn find_wrong_words(&self, words: &PostWords) -> Vec<String> {
        let change = self.change.as_ref().map(|(change, _)| change.change);
        if change == Some(PostChange::FirstLine) {
            return self.find_left_out(&words.first_line);
        }
        self.find_left_out(&words.list_parts().join("\n"))
    }
}

#[cfg(test)]
#[path = "left_out_tests.rs"]
mod tests;
