use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::types::Page;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::views::format::format_noun_count;
use crate::views::list_query::find_extra_value;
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdChoice {
    pub days: String,
    pub media: String,
    pub source: String,
    pub sort: String,
    pub brand: Option<String>,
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
        }
    }

    pub fn build_extra(&self) -> String {
        let base = format!(
            "sort={}&media={}&min_days={}",
            self.sort, self.media, self.days
        );
        match &self.brand {
            Some(brand) => format!("{base}&brand={}", encode_query_value(brand)),
            None => base,
        }
    }

    fn build_count_path(&self, search: &str) -> String {
        let view = build_source_view(&self.source);
        let text = encode_query_value(search.trim());
        format!("/ads?per_page=1&q={text}&{view}&{}", self.build_extra())
    }

    fn build_clear(&self) -> Self {
        Self {
            brand: self.brand.clone(),
            ..Self::read(ALL_SOURCES, "min_days=30")
        }
    }
}

#[component]
pub fn AdFilterSheet(controls: ListControls, on_close: EventHandler<()>) -> Element {
    let start = AdChoice::read(&(controls.source)(), &(controls.extra)());
    let mut choice = use_signal(|| start);
    let total = use_resource(move || {
        let path = choice().build_count_path(&(controls.search)());
        async move { fetch_json::<Page<serde_json::Value>>(&path).await }
    });
    let label = match &*total.read() {
        Some(Ok(page)) if page.pagination.total == 0 => "No ads fit".to_string(),
        Some(Ok(page)) => format!("Show {}", format_noun_count(page.pagination.total, "ad")),
        _ => "Show the ads".to_string(),
    };
    let save = move |_| {
        let picked = choice();
        controls.set_view(picked.source.clone());
        controls.set_extra(picked.build_extra());
        on_close.call(());
    };
    rsx! {
        div { class: "fixed inset-0 z-50 m-0 flex justify-end bg-black/60", onclick: move |_| on_close.call(()),
            div { class: "flex h-full w-full flex-col bg-background sm:max-w-md sm:border-l sm:border-border", role: "dialog", aria_label: "Filter the ads", aria_modal: true,
                onclick: move |event| event.stop_propagation(),
                div { class: "flex-1 space-y-8 overflow-y-auto px-5 py-6",
                    div { class: "flex h-11 items-center justify-between",
                        h2 { class: "text-2xl font-bold tracking-tight text-foreground", "Filter the ads" }
                        div { class: "flex items-center gap-4",
                            button { class: "h-11 cursor-pointer text-base font-semibold text-foreground", onclick: move |_| choice.set(choice().build_clear()), "Clear" }
                            button { class: "grid size-11 cursor-pointer place-items-center text-muted-foreground hover:text-foreground", aria_label: "Close", onclick: move |_| on_close.call(()), Icon { name: IconName::X } }
                        }
                    }
                    ChoiceRow { title: "Running for", options: DAYS.to_vec(), selected: choice().days, on_pick: move |days| choice.write().days = days,
                        "Brands usually stop an ad that loses money"
                    }
                    ChoiceRow { title: "Kind of ad", options: MEDIA.to_vec(), selected: choice().media, on_pick: move |media| choice.write().media = media }
                    ChoiceRow { title: "Where it runs", options: SOURCES.to_vec(), selected: choice().source, on_pick: move |source| choice.write().source = source }
                    SortList { selected: choice().sort, on_pick: move |sort| choice.write().sort = sort }
                }
                div { class: "border-t border-border px-5 pb-6 pt-3",
                    button { class: "h-[52px] w-full cursor-pointer rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85", onclick: save, "{label}" }
                }
            }
        }
    }
}

#[component]
fn ChoiceRow(
    title: &'static str,
    options: Vec<(&'static str, &'static str)>,
    selected: String,
    on_pick: EventHandler<String>,
    #[props(default)] children: Element,
) -> Element {
    rsx! {
        div { class: "space-y-3",
            p { class: "text-base font-semibold text-foreground", "{title}" }
            div { class: "flex gap-2", role: "group", aria_label: title,
                for (value, label) in options {
                    button { key: "{value}", class: "h-11 flex-1 cursor-pointer whitespace-nowrap rounded-lg px-2 text-[15px] font-semibold transition-colors", class: if value == selected { "bg-primary text-primary-foreground" } else { "bg-muted text-foreground hover:bg-muted/70" },
                        aria_pressed: value == selected, onclick: move |_| on_pick.call(value.to_string()), "{label}"
                    }
                }
            }
            p { class: "text-sm text-muted-foreground empty:hidden", {children} }
        }
    }
}

#[component]
fn SortList(selected: String, on_pick: EventHandler<String>) -> Element {
    rsx! {
        div {
            p { class: "text-base font-semibold text-foreground", "Show first" }
            div { class: "divide-y divide-border", role: "group", aria_label: "Show first",
                for (value, label) in SORTS {
                    button { key: "{value}", class: "flex h-14 w-full cursor-pointer items-center justify-between text-left text-base text-foreground", class: if value == selected { "font-semibold" },
                        aria_pressed: value == selected, onclick: move |_| on_pick.call(value.to_string()),
                        "{label}"
                        if value == selected { Icon { name: IconName::Check, class: "size-5" } }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "ad_filter_tests.rs"]
mod tests;
