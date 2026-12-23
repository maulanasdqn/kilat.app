const FIRST_PAGE: i64 = 1;
const LIKE_SPECIAL: [char; 3] = ['\\', '%', '_'];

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

    pub fn like_pattern(&self) -> Option<String> {
        let search = self.search.as_deref()?;
        let escaped: String = search
            .chars()
            .flat_map(|letter| {
                let prefix = LIKE_SPECIAL.contains(&letter).then_some('\\');
                prefix.into_iter().chain(std::iter::once(letter))
            })
            .collect();
        Some(format!("%{escaped}%"))
    }

    pub fn is_source_match(&self, source: &str) -> bool {
        self.source.as_deref().is_none_or(|wanted| wanted == source)
    }

    pub fn is_text_match(&self, texts: &[Option<&str>]) -> bool {
        let Some(search) = self.search.as_deref() else {
            return true;
        };
        let needle = search.to_lowercase();
        texts
            .iter()
            .flatten()
            .any(|text| text.to_lowercase().contains(&needle))
    }
}

#[cfg(test)]
#[path = "list_page_tests.rs"]
mod tests;
