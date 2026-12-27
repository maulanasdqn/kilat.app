use serde::{Deserialize, Serialize};

use super::brand_facts::BrandFacts;
use super::brand_profile::BrandDetails;
use super::error::DomainError;
use super::port::Result;
use super::post_owner::has_promise;

const LONGEST_LINK: usize = 500;
const BAD_LINK: &str = "Write a link that starts with https://.";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct FactLink {
    pub fact: String,
    pub link: String,
}

fn build_web_link(link: &str) -> String {
    let link = link.trim();
    let is_address = link.contains('.') && !link.contains("://");
    if is_address && !link.contains(char::is_whitespace) {
        return format!("https://{link}");
    }
    link.to_string()
}

pub fn read_link(link: &str) -> Result<String> {
    let link = link.trim();
    let has_web_start = link.starts_with("https://") || link.starts_with("http://");
    let is_valid = has_web_start && link.contains('.') && link.len() <= LONGEST_LINK;
    let error = || DomainError::InvalidInput(BAD_LINK.to_string());
    is_valid.then(|| link.to_string()).ok_or_else(error)
}

impl BrandFacts {
    fn has_fact(&self, fact: &str) -> bool {
        self.way_to_buy == fact || self.price == fact || self.others.iter().any(|row| row == fact)
    }

    fn is_open(&self, fact: &str, known: &str) -> bool {
        has_promise(fact, known) && !self.links.iter().any(|row| row.fact == fact)
    }

    #[must_use]
    pub(super) fn build_linked(self) -> Self {
        let mut links: Vec<FactLink> = Vec::new();
        for row in &self.links {
            let row = FactLink {
                fact: row.fact.trim().to_string(),
                link: build_web_link(&row.link),
            };
            let is_new = !links.iter().any(|other| other.fact == row.fact);
            if is_new && !row.link.is_empty() && self.has_fact(&row.fact) {
                links.push(row);
            }
        }
        Self { links, ..self }
    }

    pub(super) fn validate_links(&self) -> Result<()> {
        let mut links = self.links.iter();
        links.try_for_each(|row| read_link(&row.link).map(|_| ()))
    }

    #[must_use]
    pub fn build_from_site(self, website: &str) -> Self {
        let promises = self
            .list_lines()
            .into_iter()
            .filter(|fact| has_promise(fact, ""));
        let links = promises.map(|fact| FactLink {
            fact,
            link: format!("https://{website}"),
        });
        let links = links.collect();
        Self { links, ..self }
    }
}

impl BrandDetails {
    fn build_known_text(&self) -> String {
        let types = self.product_types.join("\n");
        [self.name.as_str(), self.offer.as_str(), types.as_str()].join("\n")
    }

    pub fn list_open_facts(&self) -> Vec<String> {
        let known = self.build_known_text();
        let way = std::iter::once(self.facts.way_to_buy.clone());
        let facts = way.chain(self.facts.list_lines());
        facts
            .filter(|fact| self.facts.is_open(fact, &known))
            .collect()
    }

    #[must_use]
    pub fn build_safe_facts(&self) -> BrandFacts {
        let open = self.list_open_facts();
        let select = |fact: &String| {
            let is_safe = !open.contains(fact);
            is_safe.then(|| fact.clone())
        };
        BrandFacts {
            way_to_buy: select(&self.facts.way_to_buy).unwrap_or_default(),
            price: select(&self.facts.price).unwrap_or_default(),
            others: self.facts.others.iter().filter_map(select).collect(),
            links: self.facts.links.clone(),
        }
    }
}

#[cfg(test)]
#[path = "fact_links_tests.rs"]
mod tests;
