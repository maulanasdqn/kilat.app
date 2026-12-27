use crate::api::brand_types::BrandFacts;
use crate::views::format::format_noun_count;

pub const MOST_FACTS: usize = 10;
pub const LONGEST_WAY: usize = 60;
pub const LONGEST_PRICE: usize = 80;
pub const LONGEST_FACT: usize = 120;
const ENOUGH_FACTS: usize = 3;

pub const WAYS: [(&str, &str); 3] = [
    ("Message on Instagram", "Message us on Instagram"),
    ("Call or text", "Call or text us"),
    ("At our place", "Come to our place"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactKey {
    Way,
    Price,
    Other(usize),
}

impl BrandFacts {
    pub fn count(&self) -> usize {
        let fields = [&self.way_to_buy, &self.price].into_iter();
        let facts = fields.chain(&self.others);
        facts.filter(|fact| !fact.trim().is_empty()).count()
    }

    pub fn has_few(&self) -> bool {
        self.count() < ENOUGH_FACTS
    }

    pub fn format_count(&self) -> String {
        match self.count() {
            0 => String::new(),
            count => format_noun_count(i64::try_from(count).unwrap_or(0), "fact"),
        }
    }

    pub fn list_rows(&self) -> Vec<(FactKey, String)> {
        let way = (FactKey::Way, self.way_to_buy.clone());
        let price = (FactKey::Price, self.price.clone());
        let others = self.others.iter().enumerate();
        let others = others.map(|(place, fact)| (FactKey::Other(place), fact.clone()));
        let rows = [way, price].into_iter().chain(others);
        rows.filter(|(_, fact)| !fact.is_empty()).collect()
    }

    pub fn remove(&mut self, key: FactKey) {
        match key {
            FactKey::Way => self.way_to_buy.clear(),
            FactKey::Price => self.price.clear(),
            FactKey::Other(place) if place < self.others.len() => {
                self.others.remove(place);
            }
            FactKey::Other(_) => {}
        }
    }

    pub fn remove_empty(&mut self) {
        self.others.retain(|fact| !fact.trim().is_empty());
    }
}

#[cfg(test)]
#[path = "fact_words_tests.rs"]
mod tests;
