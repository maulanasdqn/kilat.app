use super::carousel::{Card, CardWords, MAX_CARDS, MAX_LARGE, MAX_SMALL};
use super::post::{Post, PostClaim};
use super::post_check::has_unknown_number;
use super::post_owner::{build_own_claim, is_open_sentence};
use super::post_port::{PostFacts, SentenceProblem};
use super::sentences::split_sentences;

pub const FEWEST_WRITTEN: usize = 4;

fn has_room(text: &str, max: usize) -> bool {
    text.chars().count() <= max
}

pub fn build_card_facts(facts: &PostFacts, post: &Post) -> PostFacts {
    let proofs = post.proofs.iter().map(|proof| proof.sentence.as_str());
    let owner = facts.words_of_the_owner.as_deref();
    let parts = owner.into_iter().chain(proofs);
    let parts: Vec<&str> = parts.chain(post.words.list_parts()).collect();
    PostFacts {
        words_of_the_owner: Some(parts.join("\n")),
        ..facts.clone()
    }
}

fn is_open_card_text(text: &str, facts: &PostFacts, known: &str) -> bool {
    split_sentences(text)
        .iter()
        .any(|sentence| !known.contains(sentence.as_str()) && is_open_sentence(sentence, facts))
}

pub fn has_price(text: &str, facts: &PostFacts) -> bool {
    let price = facts.price.as_deref();
    price.is_some_and(|price| {
        let known = facts.build_text();
        let rest = known.replace(price, "");
        has_unknown_number(text, &rest) && !has_unknown_number(text, &known)
    })
}

pub fn build_short_rows(rows: Vec<CardWords>) -> Vec<CardWords> {
    let rows = rows.into_iter().map(|row| CardWords {
        large: row.large.split_whitespace().collect::<Vec<_>>().join(" "),
        small: row.small.split_whitespace().collect::<Vec<_>>().join(" "),
    });
    let mut rows: Vec<CardWords> = rows.filter(|row| !row.large.is_empty()).collect();
    while rows.len() > MAX_CARDS {
        rows.remove(rows.len() - 2);
    }
    rows
}

pub fn build_true_rows(
    rows: &[CardWords],
    problems: &[SentenceProblem],
    (facts, can_show): (&PostFacts, &dyn Fn(&str) -> bool),
) -> Option<Vec<CardWords>> {
    let known = facts.build_text();
    let is_good = |text: &str, max: usize| {
        has_room(text, max)
            && can_show(text)
            && !is_open_card_text(text, facts, &known)
            && !has_price(text, facts)
    };
    let build = |text: &str, number: usize, max: usize| {
        let problem = problems.iter().find(|problem| problem.number == number);
        let text = problem.map_or(text, |problem| problem.true_sentence.trim());
        (!text.is_empty() && is_good(text, max)).then(|| text.to_string())
    };
    let last = rows.len().saturating_sub(1);
    let mut good = Vec::new();
    for (place, row) in rows.iter().enumerate() {
        let Some(large) = build(&row.large, place * 2 + 1, MAX_LARGE) else {
            if place == 0 || place == last {
                return None;
            }
            continue;
        };
        let small = build(&row.small, place * 2 + 2, MAX_SMALL).unwrap_or_default();
        good.push(CardWords { large, small });
    }
    (good.len() >= FEWEST_WRITTEN).then_some(good)
}

pub fn find_card_claim(
    (cards, old): (&[Card], &[Card]),
    post: &Post,
    facts: &PostFacts,
) -> Option<PostClaim> {
    let old: Vec<&str> = old.iter().flat_map(Card::list_texts).collect();
    let known = facts.build_text();
    let texts = cards.iter().flat_map(Card::list_texts);
    let texts = texts.filter(|text| !old.contains(text));
    let mut sentences = texts.flat_map(split_sentences);
    let is_proven = |sentence: &str| post.proofs.iter().any(|proof| proof.sentence == sentence);
    let open = sentences.find(|sentence| {
        !is_proven(sentence)
            && !known.contains(sentence.as_str())
            && is_open_sentence(sentence, facts)
    })?;
    Some(build_own_claim(&open, facts))
}

#[cfg(test)]
#[path = "carousel_check_tests.rs"]
mod tests;
