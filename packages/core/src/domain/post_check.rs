use super::brand_index::format_name_key;
use super::marketing::AdDraft;
use super::post::{Post, PostClaim, PostProduct, PostWords};
use super::post_owner::{build_own_claim, is_open_sentence};
use super::post_port::PostFacts;
use super::text_fold::fold_text;

const COPIED_WORDS: usize = 5;
const SHORTEST_COPY: usize = 4;
const SHORTEST_NAME: usize = 4;
const SENTENCE_ENDS: [char; 4] = ['.', '!', '?', '\u{2026}'];
const WHOLE_CURRENCIES: [&str; 5] = ["IDR", "JPY", "KRW", "VND", "CLP"];
const SIGNS: [(&str, &str); 3] = [("USD", "$"), ("EUR", "\u{20ac}"), ("GBP", "\u{a3}")];
const CENTS: i64 = 100;

pub fn split_sentences(text: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    for line in text.lines() {
        let mut current = String::new();
        for word in line.split_whitespace() {
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
            if word.ends_with(SENTENCE_ENDS) {
                sentences.push(std::mem::take(&mut current));
            }
        }
        if !current.is_empty() {
            sentences.push(current);
        }
    }
    sentences
}

pub fn list_sentences(words: &PostWords) -> Vec<String> {
    let parts = words.list_parts().into_iter();
    parts.flat_map(split_sentences).collect()
}

pub(super) fn build_number(text: &str) -> String {
    let text = text.trim_matches(|letter: char| !letter.is_ascii_digit());
    let is_cents = |(_, end): &(&str, &str)| end.len() == 2;
    let (whole, cents) = text
        .rsplit_once(['.', ','])
        .filter(is_cents)
        .unwrap_or((text, ""));
    let mut number: String = whole.chars().filter(char::is_ascii_digit).collect();
    let cents = cents.trim_end_matches('0');
    if !cents.is_empty() {
        number = format!("{number}.{cents}");
    }
    number
}

fn list_numbers(text: &str) -> Vec<String> {
    let parts =
        text.split(|letter: char| !letter.is_ascii_digit() && !['.', ','].contains(&letter));
    let numbers = parts.map(build_number);
    numbers.filter(|number| !number.is_empty()).collect()
}

pub fn has_unknown_number(sentence: &str, facts: &str) -> bool {
    let known = list_numbers(facts);
    list_numbers(sentence)
        .iter()
        .any(|number| !known.contains(number))
}

pub fn list_words(text: &str) -> Vec<String> {
    let text = fold_text(text);
    let words = text.split(|letter: char| !letter.is_alphanumeric());
    words
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

fn has_run(words: &[String], run: &[String]) -> bool {
    words.windows(run.len()).any(|other| other == run)
}

fn has_copied_run(part: &str, ad_text: &str, facts: &str) -> bool {
    let part = list_words(part);
    let facts = list_words(facts);
    split_sentences(ad_text).iter().any(|sentence| {
        let sentence = list_words(sentence);
        let size = sentence.len().clamp(SHORTEST_COPY, COPIED_WORDS);
        let mut runs = sentence.windows(size);
        runs.any(|run| has_run(&part, run) && !has_run(&facts, run))
    })
}

fn has_brand_name(words: &PostWords, brand: &str, facts: &str) -> bool {
    let key = format_name_key(brand);
    let name = format!(" {} ", list_words(&key).join(" "));
    if name.trim().chars().count() < SHORTEST_NAME {
        return false;
    }
    let is_in = |text: &str| format!(" {} ", list_words(text).join(" ")).contains(&name);
    is_in(&words.list_parts().join("\n")) && !is_in(facts)
}

pub fn is_too_close(words: &PostWords, ad: &AdDraft, facts: &str) -> bool {
    let brand = ad.brand.as_deref().unwrap_or_default();
    let texts = [Some(ad.title.as_str()), ad.body.as_deref()];
    let mut parts = words.list_parts().into_iter();
    let is_copy = parts.any(|part| {
        let mut texts = texts.iter().flatten();
        texts.any(|text| has_copied_run(part, text, facts))
    });
    is_copy || has_brand_name(words, brand, facts)
}

pub fn build_true_claim(sentence: &str, true_sentence: &str, facts: &str) -> PostClaim {
    let text = true_sentence.trim();
    let is_true = !text.is_empty() && text != sentence && !has_unknown_number(text, facts);
    PostClaim {
        true_sentence: is_true.then(|| text.to_string()),
        ..PostClaim::build(sentence)
    }
}

pub(super) fn replace_part(part: &str, old: &str, new: &str) -> String {
    let lines = part.lines().map(|line| {
        let sentences = split_sentences(line).into_iter();
        let sentences = sentences.map(|text| if text == old { new.to_string() } else { text });
        let sentences: Vec<String> = sentences.filter(|text| !text.is_empty()).collect();
        sentences.join(" ")
    });
    let lines: Vec<String> = lines.collect();
    lines.join("\n").trim().to_string()
}

pub fn replace_sentence(words: &PostWords, old: &str, new: &str) -> PostWords {
    PostWords {
        first_line: replace_part(&words.first_line, old, new),
        text: replace_part(&words.text, old, new),
        last_line: replace_part(&words.last_line, old, new),
    }
}

pub fn list_open_claims(post: &Post, words: &PostWords, facts: &PostFacts) -> Vec<PostClaim> {
    let mut claims = Vec::new();
    let known = post.list_moved_sentences();
    for sentence in list_sentences(words) {
        if post.proofs.iter().any(|proof| proof.sentence == sentence) {
            continue;
        }
        let old = post.claims.iter().find(|claim| claim.sentence == sentence);
        if let Some(claim) = old {
            claims.push(claim.clone());
        } else if !known.contains(&sentence) && is_open_sentence(&sentence, facts) {
            claims.push(build_own_claim(&sentence, facts));
        }
    }
    claims
}

impl PostProduct {
    pub fn format_price(&self) -> Option<String> {
        let price = self.price?;
        if WHOLE_CURRENCIES.contains(&self.currency.as_str()) {
            return Some(format!("{price} {}", self.currency));
        }
        let amount = format!("{}.{:02}", price / CENTS, price % CENTS);
        let sign = SIGNS.iter().find(|(code, _)| *code == self.currency);
        Some(match sign {
            Some((_, sign)) => format!("{sign}{amount}"),
            None => format!("{amount} {}", self.currency),
        })
    }
}

#[cfg(test)]
#[path = "post_check_tests.rs"]
mod tests;
