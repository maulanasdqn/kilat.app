use super::post::{ChangeRequest, Post, PostClaim};
use super::post_check::{build_true_claim, has_unknown_number, list_words};
use super::post_port::PostFacts;

const PROMISE_WORDS: &str = include_str!("promise_words.tsv");
const SHORTEST_SHARED: usize = 4;

fn has_phrase(text: &str, phrase: &str) -> bool {
    match phrase.strip_suffix('*') {
        Some(start) => text.contains(&format!(" {start}")),
        None => text.contains(&format!(" {phrase} ")),
    }
}

pub fn has_promise(sentence: &str, shop_text: &str) -> bool {
    let build = |text: &str| format!(" {} ", list_words(text).join(" "));
    let (sentence, shop_text) = (build(sentence), build(shop_text));
    let mut phrases = PROMISE_WORDS.lines();
    phrases.any(|phrase| has_phrase(&sentence, phrase) && !has_phrase(&shop_text, phrase))
}

pub fn is_open_sentence(sentence: &str, facts: &PostFacts) -> bool {
    has_unknown_number(sentence, &facts.build_text())
        || has_promise(sentence, &facts.build_shop_text())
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
    let owner_words = list_words(owner_text);
    let mut words = list_words(sentence).into_iter();
    words.any(|word| word.chars().count() >= SHORTEST_SHARED && owner_words.contains(&word))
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
