use super::brand_facts::BrandFacts;
use super::brand_profile::{BrandDetails, SetupStep};
use super::brand_site::find_language;
use super::post_check::list_words;
use super::product_type::build_top_types;

const PEOPLE_WORDS: &str = include_str!("people_words.tsv");
const ZONE_ROWS: &str = include_str!("zone_countries.tsv");

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToldBrand {
    pub name: String,
    pub offer: String,
    pub way_to_buy: String,
    pub language: Option<String>,
}

fn find_buyers(offer: &str) -> String {
    let rest = offer.split_once(" for ").map(|(_, rest)| rest.trim());
    let is_person = |word: &String| PEOPLE_WORDS.lines().any(|known| known == word);
    let people = rest.filter(|rest| list_words(rest).iter().any(is_person));
    let mut letters = people.unwrap_or_default().trim_end_matches('.').chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}

pub fn find_zone_country(zone: &str) -> Option<&'static str> {
    let mut rows = ZONE_ROWS.lines().filter_map(|row| row.split_once('\t'));
    rows.find(|(known, _)| *known == zone).map(|(_, code)| code)
}

impl ToldBrand {
    pub fn build_details(self) -> BrandDetails {
        let product_types = build_top_types(std::iter::once(self.offer.as_str()));
        let language = self.language.as_deref().and_then(find_language);
        BrandDetails {
            step: SetupStep::Check,
            name: self.name,
            buyers: find_buyers(&self.offer),
            offer: self.offer,
            language: language.map(str::to_string),
            is_service: product_types.is_empty(),
            product_types,
            facts: BrandFacts {
                way_to_buy: self.way_to_buy,
                ..BrandFacts::default()
            },
            ..BrandDetails::default()
        }
        .build_clean()
    }
}

#[cfg(test)]
#[path = "told_brand_tests.rs"]
mod tests;
