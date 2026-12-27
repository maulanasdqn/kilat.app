use super::key_words::has_most_words;
use super::post::{ChangeRequest, Post, PostClaim};
use super::post_check::{build_true_claim, has_unknown_number, list_words};
use super::post_port::PostFacts;

const PROMISE_WORDS: &str = include_str!("promise_words.tsv");
const PROMISE_PAIRS: &str = include_str!("promise_pairs.tsv");
const FACT_WORDS: &str = include_str!("fact_words.tsv");

fn has_phrase(text: &str, phrase: &str) -> bool {
    if let Some(part) = phrase.strip_prefix('*') {
        return text.contains(part.trim_end_matches('*'));
    }
    match phrase.strip_suffix('*') {
        Some(start) => text.contains(&format!(" {start}")),
        None => text.contains(&format!(" {phrase} ")),
    }
}

fn build_plain_text(text: &str) -> String {
    format!(" {} ", list_words(text).join(" "))
}

fn has_new_phrase(phrases: &str, (sentence, shop_text): (&str, &str)) -> bool {
    let (sentence, shop_text) = (build_plain_text(sentence), build_plain_text(shop_text));
    let mut phrases = phrases.lines();
    phrases.any(|phrase| has_phrase(&sentence, phrase) && !has_phrase(&shop_text, phrase))
}

fn has_new_pair((changes, targets): (&str, &str), (sentence, shop_text): (&str, &str)) -> bool {
    if !changes.split('|').any(|word| has_phrase(sentence, word)) {
        return false;
    }
    let is_known = changes.split('|').any(|word| has_phrase(shop_text, word));
    let mut targets = targets.split('|').filter(|word| has_phrase(sentence, word));
    targets.any(|word| !is_known || !has_phrase(shop_text, word))
}

pub fn has_promise(sentence: &str, shop_text: &str) -> bool {
    if has_new_phrase(PROMISE_WORDS, (sentence, shop_text)) {
        return true;
    }
    let (sentence, shop_text) = (build_plain_text(sentence), build_plain_text(shop_text));
    let mut pairs = PROMISE_PAIRS.lines().filter_map(|row| row.split_once('\t'));
    pairs.any(|pair| has_new_pair(pair, (&sentence, &shop_text)))
}

pub fn has_open_fact(sentence: &str, shop_text: &str) -> bool {
    has_new_phrase(FACT_WORDS, (sentence, shop_text))
}

pub fn is_open_sentence(sentence: &str, facts: &PostFacts) -> bool {
    let shop_text = facts.build_shop_text();
    has_unknown_number(sentence, &facts.build_text())
        || has_promise(sentence, &shop_text)
        || has_open_fact(sentence, &shop_text)
}

pub fn build_owner_text(post: &Post, change: Option<&ChangeRequest>) -> String {
    let claims = post.claims.iter().filter(|claim| claim.is_own);
    let claims = claims.map(|claim| claim.sentence.as_str());
    let proofs = post.proofs.iter().map(|proof| proof.sentence.as_str());
    let wish = change.and_then(|change| change.wish.as_deref());
    let lines = [wish, post.idea.as_deref()].into_iter().flatten();
    let lines: Vec<&str> = lines.chain(claims).chain(proofs).collect();
    lines.join("\n")
}

fn is_own_sentence(sentence: &str, owner_text: &str, facts: &PostFacts) -> bool {
    let facts = facts.build_text();
    if has_unknown_number(sentence, &facts) {
        return !has_unknown_number(sentence, &format!("{facts}\n{owner_text}"));
    }
    has_most_words(sentence, owner_text)
}

pub fn build_own_claim(sentence: &str, facts: &PostFacts) -> PostClaim {
    PostClaim {
        is_own: true,
        needs_link: has_promise(sentence, &facts.build_shop_text()),
        ..PostClaim::build(sentence)
    }
}

pub fn build_claim(
    sentence: &str,
    (true_sentence, owner_text): (&str, &str),
    facts: &PostFacts,
) -> PostClaim {
    let own = build_own_claim(sentence, facts);
    if is_own_sentence(sentence, owner_text, facts) {
        return own;
    }
    PostClaim {
        needs_link: own.needs_link,
        ..build_true_claim(sentence, true_sentence, &facts.build_text())
    }
}

impl PostClaim {
    pub fn build(sentence: &str) -> Self {
        Self {
            sentence: sentence.to_string(),
            true_sentence: None,
            is_own: false,
            needs_link: false,
            price: None,
        }
    }

    pub fn can_accept(&self) -> bool {
        self.is_own && !self.needs_link
    }
}

#[cfg(test)]
#[path = "post_owner_tests.rs"]
mod tests;
