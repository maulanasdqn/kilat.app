use crate::views::filter_sheet::build_choices;
use crate::views::filter_sheet::Choices;
use crate::views::list_query::find_extra_value;
use crate::views::paged_list::build_source_view;
use crate::views::paged_list::encode_query_value;
use crate::views::paged_list::ALL_SOURCES;
use crate::views::place_words::BEST_PLACE;
use crate::views::place_words::CLIMBING;

pub const ANY: &str = "all";
const MOST_SOLD: &str = "sold";
const SHOPIFY: &str = "shopify";
const PRICE_SORTS: [&str; 2] = ["price_high", "price_low"];
const SORTS: [(&str, &str); 6] = [
    (MOST_SOLD, "Most sold in total"),
    (CLIMBING, "Climbing this week"),
    (BEST_PLACE, "Best sellers of these shops"),
    ("newest", "Newest"),
    ("price_high", "Highest price"),
    ("price_low", "Lowest price"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProductChoice {
    pub source: String,
    pub sort: String,
    pub days: String,
    pub currency: String,
    pub has_market_sales: bool,
}

fn has_sales(source: &str, has_market_sales: bool) -> bool {
    match source {
        ALL_SOURCES => has_market_sales,
        name => name != SHOPIFY,
    }
}

fn find_default_sort(source: &str, has_market_sales: bool) -> &'static str {
    if has_sales(source, has_market_sales) {
        MOST_SOLD
    } else {
        CLIMBING
    }
}

impl ProductChoice {
    pub fn read(source: &str, extra: &str, has_market_sales: bool) -> Self {
        let find = |key: &str, other: &str| {
            find_extra_value(extra, key).unwrap_or_else(|| other.to_string())
        };
        let first = find_default_sort(source, has_market_sales);
        let sort = find("sort", first);
        let is_missing = sort == MOST_SOLD && first != MOST_SOLD;
        Self {
            source: source.to_string(),
            has_market_sales,
            sort: if is_missing { first.to_string() } else { sort },
            days: find("launched_within_days", ANY),
            currency: find("currency", ANY),
        }
    }

    pub fn build_extra(&self) -> String {
        let mut parts = vec![format!("sort={}", self.sort)];
        for (key, value) in [
            ("launched_within_days", &self.days),
            ("currency", &self.currency),
        ] {
            if value != ANY {
                parts.push(format!("{key}={}", encode_query_value(value)));
            }
        }
        parts.join("&")
    }

    pub fn find_title(&self) -> String {
        let found = SORTS.iter().find(|(value, _)| *value == self.sort);
        let title = found.map_or(SORTS[0].1, |(_, label)| label);
        if self.currency == ANY {
            return title.to_string();
        }
        format!("{title}, in {}", self.currency)
    }

    pub fn find_first_sort(&self) -> String {
        find_default_sort(&self.source, self.has_market_sales).to_string()
    }

    pub fn set_source(&mut self, source: String) {
        self.source = source;
        self.set_currency(ANY.to_string());
        if [MOST_SOLD, CLIMBING, BEST_PLACE].contains(&self.sort.as_str()) {
            self.sort = self.find_first_sort();
        }
    }

    pub fn set_currency(&mut self, currency: String) {
        self.currency = currency;
        if self.currency == ANY && PRICE_SORTS.contains(&self.sort.as_str()) {
            self.sort = self.find_first_sort();
        }
    }

    pub fn set_sort(&mut self, sort: String, codes: &[String]) {
        if PRICE_SORTS.contains(&sort.as_str()) && self.currency == ANY {
            self.currency = codes.first().cloned().unwrap_or_else(|| ANY.to_string());
        }
        self.sort = sort;
    }

    pub fn build_count_path(&self, search: &str) -> String {
        let view = build_source_view(&self.source);
        let text = encode_query_value(search.trim());
        format!(
            "/products?per_page=1&q={text}&{view}&{}",
            self.build_extra()
        )
    }
}

pub fn list_sorts(choice: &ProductChoice, codes: &[String]) -> Choices {
    let has_one_currency = choice.currency != ANY || codes.len() == 1;
    let is_shown = |value: &str| match value {
        MOST_SOLD => has_sales(&choice.source, choice.has_market_sales),
        CLIMBING | BEST_PLACE => matches!(choice.source.as_str(), ALL_SOURCES | SHOPIFY),
        _ => true,
    };
    build_choices(&SORTS)
        .into_iter()
        .filter(|(value, _)| is_shown(value))
        .filter(|(value, _)| has_one_currency || !PRICE_SORTS.contains(&value.as_str()))
        .collect()
}

#[cfg(test)]
#[path = "product_choice_tests.rs"]
mod tests;
