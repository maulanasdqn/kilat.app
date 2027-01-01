use dioxus::prelude::*;

use crate::views::filter_sheet::build_choices;
use crate::views::filter_sheet::use_match_label;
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

pub const ANY_TIME: &str = "0";
const ALL_MEDIA: &str = "all";
const LONG_DAYS: &str = "30";
const LONGEST: &str = "running";
const DAYS: [(&str, &str); 4] = [
    (ANY_TIME, "Any time"),
    (LONG_DAYS, "30 days"),
    ("60", "60 days"),
    ("90", "90 days"),
];
const MEDIA: [(&str, &str); 3] = [(ALL_MEDIA, "All"), ("video", "Video"), ("image", "Picture")];
const SOURCES: [(&str, &str); 3] = [
    (ALL_SOURCES, "All"),
    ("meta_ads", "Meta"),
    ("google_ads", "Google"),
];
const SORTS: [(&str, &str); 2] = [(LONGEST, "Longest running"), ("newest", "Newest")];

pub fn is_market_wide(extra: &str) -> bool {
    let has = |key: &str| find_extra_value(extra, key).is_some();
    !has("brand") && !has("product") && !has("country")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdChoice {
    pub days: String,
    pub media: String,
    pub source: String,
    pub sort: String,
    pub brand: Option<String>,
    pub product: Option<String>,
    pub country: Option<String>,
}

impl AdChoice {
    pub fn read(source: &str, extra: &str) -> Self {
        let find = |key: &str, other: &str| {
            find_extra_value(extra, key).unwrap_or_else(|| other.to_string())
        };
        Self {
            days: find("min_days", ANY_TIME),
            media: find("media", ALL_MEDIA),
            source: source.to_string(),
            sort: find("sort", LONGEST),
            brand: find_extra_value(extra, "brand"),
            product: find_extra_value(extra, "product"),
            country: find_extra_value(extra, "country"),
        }
    }

    pub fn build_extra(&self) -> String {
        let mut parts = vec![format!(
            "sort={}&media={}&min_days={}",
            self.sort, self.media, self.days
        )];
        for (key, value) in [
            ("brand", &self.brand),
            ("product", &self.product),
            ("country", &self.country),
        ] {
            if let Some(value) = value {
                parts.push(format!("{key}={}", encode_query_value(value)));
            }
        }
        parts.join("&")
    }

    pub fn build_count_path(&self, search: &str) -> String {
        let view = build_source_view(&self.source);
        let text = encode_query_value(search.trim());
        format!("/ads?per_page=1&q={text}&{view}&{}", self.build_extra())
    }

    pub fn build_all(&self) -> Self {
        Self {
            days: ANY_TIME.to_string(),
            sort: self.sort.clone(),
            ..self.build_clear()
        }
    }

    pub fn is_narrow(&self) -> bool {
        self.build_all() != *self
    }

    pub fn count_changes(&self) -> usize {
        let clear = self.build_clear();
        let changes = [
            self.days != clear.days,
            self.media != clear.media,
            self.source != clear.source,
            self.sort != clear.sort,
        ];
        changes.into_iter().filter(|is_changed| *is_changed).count()
    }

    fn build_clear(&self) -> Self {
        Self {
            brand: self.brand.clone(),
            product: self.product.clone(),
            country: self.country.clone(),
            ..Self::read(ALL_SOURCES, "min_days=30")
        }
    }
}

#[component]
pub fn ShowAdFilterSheet(controls: ListControls, on_close: EventHandler<()>) -> Element {
    let start = AdChoice::read(&(controls.source)(), &(controls.extra)());
    let mut choice = use_signal(|| start);
    let market = use_market();
    let path = use_memo(move || {
        let path = choice().build_count_path(&(controls.search)());
        let view = market.find_view().unwrap_or_default();
        if is_market_wide(&(controls.extra)()) {
            return add_view(&path, &view);
        }
        path
    });
    let label = use_match_label("ad", path.into());
    let save = move |()| {
        let picked = choice();
        controls.set_view(picked.source.clone());
        controls.set_extra(picked.build_extra());
        on_close.call(());
    };
    rsx! {
        ShowFilterSheet { title: "Filter the ads", label, on_save: save, on_clear: move |()| { let clear = choice().build_clear(); choice.set(clear); }, on_close,
            ShowChoiceRow { title: "Running for", options: build_choices(&DAYS), selected: choice().days, on_pick: move |days| choice.write().days = days,
                "Brands usually stop an ad that loses money"
            }
            ShowChoiceRow { title: "Kind of ad", options: build_choices(&MEDIA), selected: choice().media, on_pick: move |media| choice.write().media = media }
            ShowChoiceRow { title: "Where it runs", options: build_choices(&SOURCES), selected: choice().source, on_pick: move |source| choice.write().source = source }
            ShowSortList { options: build_choices(&SORTS), selected: choice().sort, on_pick: move |sort| choice.write().sort = sort }
        }
    }
}

#[cfg(test)]
#[path = "ad_filter_tests.rs"]
mod tests;
