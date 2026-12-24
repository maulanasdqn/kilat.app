use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::views::filter_sheet::build_choices;
use crate::views::filter_sheet::use_match_label;
use crate::views::filter_sheet::Choices;
use crate::views::filter_sheet::ShowChoiceRow;
use crate::views::filter_sheet::ShowFilterSheet;
use crate::views::filter_sheet::ShowSortList;
use crate::views::list_query::find_extra_value;
use crate::views::market::add_view;
use crate::views::market::use_market;
use crate::views::paged_list::build_source_view;
use crate::views::paged_list::encode_query_value;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ALL_SOURCES;

const ANY: &str = "all";
const MOST_SOLD: &str = "sold";
const PRICE_SORTS: [&str; 2] = ["price_high", "price_low"];
const DAYS: [(&str, &str); 4] = [
    (ANY, "Any time"),
    ("7", "7 days"),
    ("30", "30 days"),
    ("90", "90 days"),
];
const SOURCES: [(&str, &str); 4] = [
    (ALL_SOURCES, "All"),
    ("tokopedia", "Tokopedia"),
    ("lazada", "Lazada"),
    ("shopify", "Shopify"),
];
const SORTS: [(&str, &str); 4] = [
    (MOST_SOLD, "Most sold in total"),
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
}

impl ProductChoice {
    pub fn read(source: &str, extra: &str) -> Self {
        let find = |key: &str, other: &str| {
            find_extra_value(extra, key).unwrap_or_else(|| other.to_string())
        };
        Self {
            source: source.to_string(),
            sort: find("sort", MOST_SOLD),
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

    fn set_source(&mut self, source: String) {
        self.source = source;
        self.set_currency(ANY.to_string());
    }

    fn set_currency(&mut self, currency: String) {
        self.currency = currency;
        if self.currency == ANY && PRICE_SORTS.contains(&self.sort.as_str()) {
            self.sort = MOST_SOLD.to_string();
        }
    }

    fn pick_sort(&mut self, sort: String, codes: &[String]) {
        if PRICE_SORTS.contains(&sort.as_str()) && self.currency == ANY {
            self.currency = codes.first().cloned().unwrap_or_else(|| ANY.to_string());
        }
        self.sort = sort;
    }

    fn build_count_path(&self, search: &str) -> String {
        let view = build_source_view(&self.source);
        let text = encode_query_value(search.trim());
        format!(
            "/products?per_page=1&q={text}&{view}&{}",
            self.build_extra()
        )
    }
}

fn build_currency_choices(codes: &[String]) -> Choices {
    let any = (ANY.to_string(), "All".to_string());
    let rest = codes.iter().map(|code| (code.clone(), code.clone()));
    std::iter::once(any).chain(rest).collect()
}

fn list_sorts(choice: &ProductChoice, codes: &[String]) -> Choices {
    let has_one_currency = choice.currency != ANY || codes.len() == 1;
    build_choices(&SORTS)
        .into_iter()
        .filter(|(value, _)| has_one_currency || !PRICE_SORTS.contains(&value.as_str()))
        .collect()
}

#[component]
pub fn ShowProductFilterSheet(controls: ListControls, on_close: EventHandler<()>) -> Element {
    let start = ProductChoice::read(&(controls.source)(), &(controls.extra)());
    let mut choice = use_signal(|| start);
    let market = use_market();
    let path = use_memo(move || {
        let path = choice().build_count_path(&(controls.search)());
        add_view(&path, &market.find_view().unwrap_or_default())
    });
    let mut sources = build_choices(&SOURCES);
    sources.retain(|(value, _)| market.has_source(value));
    let label = use_match_label("product", path.into());
    let source = use_memo(move || choice().source);
    let found = use_resource(move || {
        let view = market.find_view().unwrap_or_default();
        let path = format!("/products/currencies?{}", build_source_view(&source()));
        let path = add_view(&path, &view);
        async move { fetch_json::<Vec<String>>(&path).await }
    });
    let codes = found
        .read()
        .clone()
        .and_then(Result::ok)
        .unwrap_or_default();
    let known_codes = codes.clone();
    let save = move |()| {
        let picked = choice();
        controls.set_view(picked.source.clone());
        controls.set_extra(picked.build_extra());
        on_close.call(());
    };
    rsx! {
        ShowFilterSheet { title: "Filter the products", label, on_save: save, on_clear: move |()| choice.set(ProductChoice::read(ALL_SOURCES, "")), on_close,
            ShowChoiceRow { title: "Where it sells", options: sources, selected: choice().source, on_pick: move |source| choice.write().set_source(source) }
            ShowChoiceRow { title: "New in the shop for", options: build_choices(&DAYS), selected: choice().days, on_pick: move |days| choice.write().days = days }
            if codes.len() > 1 {
                ShowChoiceRow { title: "Currency", options: build_currency_choices(&codes), selected: choice().currency, on_pick: move |code| choice.write().set_currency(code),
                    if choice().currency == ANY { "Choose one currency to sort by price" }
                }
            }
            ShowSortList { options: list_sorts(&choice(), &codes), selected: choice().sort, on_pick: move |sort| choice.write().pick_sort(sort, &known_codes) }
        }
    }
}

#[cfg(test)]
#[path = "product_filter_tests.rs"]
mod tests;
