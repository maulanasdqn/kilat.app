use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::brand_profile::{format_short_text, BrandDetails};
use super::error::DomainError;
use super::fact_links::FactLink;
use super::key_words::has_most_words;
use super::left_match::LeftOut;
use super::port::Result;
use super::post::Post;
use super::post_batch::PostBatch;
use super::post_check::has_unknown_number;
use super::post_owner::{has_open_fact, has_promise};
use super::post_port::PostFacts;

pub const MOST_FACTS: usize = 10;
const MOST_SITE_FACTS: usize = 5;
const LONGEST_FACT: usize = 120;
const LONGEST_WAY: usize = 60;
const LONGEST_PRICE: usize = 80;
const TOO_MANY: &str = "Write 10 facts at most.";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct BrandFacts {
    pub way_to_buy: String,
    pub price: String,
    pub others: Vec<String>,
    pub links: Vec<FactLink>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FactTurn {
    pub place: usize,
    pub has_way: bool,
}

fn build_others(others: &[String]) -> Vec<String> {
    let others = others.iter().map(|fact| {
        let fact = format_short_text(fact, LONGEST_FACT);
        fact.trim_end_matches('.').to_string()
    });
    let mut kept: Vec<String> = Vec::new();
    for fact in others.filter(|fact| !fact.is_empty()) {
        let key = fact.to_lowercase();
        if !kept.iter().any(|other| other.to_lowercase() == key) {
            kept.push(fact);
        }
    }
    kept
}

pub fn list_shown_facts(facts: &[String], site_text: &str) -> Vec<String> {
    let is_shown = |fact: &&String| {
        fact.chars().count() <= LONGEST_FACT
            && !fact.contains('@')
            && !fact.contains("://")
            && has_most_words(fact, site_text)
            && !has_unknown_number(fact, site_text)
            && !has_promise(fact, site_text)
            && !has_open_fact(fact, site_text)
    };
    let shown: Vec<String> = facts.iter().filter(is_shown).cloned().collect();
    build_others(&shown)
        .into_iter()
        .take(MOST_SITE_FACTS)
        .collect()
}

fn select_filled(first: String, second: &str) -> String {
    if first.is_empty() {
        second.to_string()
    } else {
        first
    }
}

impl BrandFacts {
    #[must_use]
    pub fn build_clean(self) -> Self {
        Self {
            way_to_buy: format_short_text(&self.way_to_buy, LONGEST_WAY),
            price: format_short_text(&self.price, LONGEST_PRICE),
            others: build_others(&self.others),
            links: self.links,
        }
        .build_linked()
    }

    pub fn validate(&self) -> Result<()> {
        if self.others.len() > MOST_FACTS {
            return Err(DomainError::InvalidInput(TOO_MANY.to_string()));
        }
        self.validate_links()
    }

    pub fn is_empty(&self) -> bool {
        self.way_to_buy.is_empty() && self.price.is_empty() && self.others.is_empty()
    }

    pub fn list_lines(&self) -> Vec<String> {
        let price = Some(self.price.clone()).filter(|price| !price.is_empty());
        price.into_iter().chain(self.others.clone()).collect()
    }

    fn merge_old(self, old: &Self) -> Self {
        Self {
            way_to_buy: select_filled(self.way_to_buy, &old.way_to_buy),
            price: select_filled(self.price, &old.price),
            others: if self.others.is_empty() {
                old.others.clone()
            } else {
                self.others
            },
            links: [self.links, old.links.clone()].concat(),
        }
        .build_linked()
    }
}

impl BrandDetails {
    #[must_use]
    pub fn build_with_old(self, old: &Self) -> Self {
        let is_same = self.website == old.website;
        let has_old = is_same && self.website.is_some() && !old.facts.is_empty();
        let facts = if has_old {
            old.facts.clone()
        } else if old.website.is_none() {
            self.facts.merge_old(&old.facts)
        } else {
            self.facts
        };
        let left_out = if is_same {
            old.left_out.clone()
        } else {
            self.left_out
        };
        Self {
            left_out,
            facts,
            ..self
        }
    }
}

impl FactTurn {
    pub fn build(post: &Post, times: &[DateTime<Utc>], batch: Option<&PostBatch>) -> Self {
        let place = times.iter().filter(|at| **at < post.created_at).count();
        let row = batch.and_then(|batch| batch.find_place(post.id));
        let has_way = post.article.is_some() || row.unwrap_or(place).is_multiple_of(2);
        Self { place, has_way }
    }
}

impl PostBatch {
    pub fn find_place(&self, post_id: Uuid) -> Option<usize> {
        let mut rows = self.rows.iter();
        rows.position(|row| row.post_id == Some(post_id))
    }
}

impl PostFacts {
    #[must_use]
    pub fn build_turn(self, turn: FactTurn, left_out: LeftOut) -> Self {
        let mut lines = self.facts_of_the_brand;
        lines.retain(|fact| !left_out.is_in(fact));
        let count = lines.len().max(1);
        lines.rotate_left(turn.place % count);
        let way = self.way_to_buy;
        Self {
            facts_of_the_brand: lines,
            way_to_buy: way.filter(|way| turn.has_way && !left_out.is_in(way)),
            ..self
        }
    }
}

#[cfg(test)]
#[path = "brand_facts_tests.rs"]
mod tests;
