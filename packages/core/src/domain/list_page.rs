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
        let found: Vec<String> = texts
            .iter()
            .flatten()
            .map(|text| text.to_lowercase())
            .collect();
        self.get_search_words()
            .iter()
            .all(|word| found.iter().any(|text| text.contains(word)))
    }

    pub fn get_search_key(&self) -> String {
        let search = self.search.as_deref().unwrap_or_default().to_lowercase();
        search.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn get_search_words(&self) -> Vec<String> {
        let search = self.search.as_deref().unwrap_or_default().to_lowercase();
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
