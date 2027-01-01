use super::product_type::find_type_name;
use super::text_fold::{build_search_text, fold_text};

const FIRST_PAGE: i64 = 1;
const MAX_SEARCH_WORDS: usize = 8;

#[derive(Debug, Clone, PartialEq)]
pub struct ListFilter {
    pub source: Option<String>,
    pub search: Option<String>,
    pub page: i64,
    pub per_page: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemPage<T> {
    pub items: Vec<T>,
    pub total: i64,
}

impl ListFilter {
    pub fn offset(&self) -> i64 {
        (self.page.max(FIRST_PAGE) - FIRST_PAGE) * self.per_page
    }

    pub fn is_source_match(&self, source: &str) -> bool {
        self.source.as_deref().is_none_or(|wanted| wanted == source)
    }

    pub fn is_text_match(&self, texts: &[Option<&str>]) -> bool {
        let found = build_search_text(texts);
        self.get_search_words()
            .iter()
            .all(|word| found.contains(word))
    }

    pub fn is_niche_match(&self, niches: &[String]) -> bool {
        let words = self.get_search_words();
        let has_words = |niche: &String| {
            let text = fold_text(niche);
            let mut wanted = words.iter();
            wanted.all(|word| text.split_whitespace().any(|part| part.starts_with(word)))
        };
        !words.is_empty() && niches.iter().any(has_words)
    }

    pub fn get_search_key(&self) -> String {
        let search = fold_text(self.search.as_deref().unwrap_or_default());
        search.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn find_search_type(&self) -> Option<&'static str> {
        find_type_name(self.search.as_deref()?)
    }

    pub fn get_search_words(&self) -> Vec<String> {
        let search = fold_text(self.search.as_deref().unwrap_or_default());
        search
            .split_whitespace()
            .take(MAX_SEARCH_WORDS)
            .map(String::from)
            .collect()
    }
}

#[cfg(test)]
#[path = "list_page_tests.rs"]
mod tests;
