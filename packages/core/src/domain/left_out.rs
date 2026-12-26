use super::brand_profile::format_short_text;
use super::carousel::CardWords;
use super::error::DomainError;
use super::port::Result;
use super::post::{PostChange, PostWords};
use super::post_check::list_words;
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

impl WriteRequest {
    fn build_open_text(&self) -> String {
        let change = self.change.as_ref();
        let wish = change.and_then(|(change, _)| change.wish.as_deref());
        let parts = [
            &self.facts.brand,
            &self.facts.product,
            wish.unwrap_or_default(),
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
