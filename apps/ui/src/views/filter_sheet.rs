use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::page_counts::PageCounts;
use crate::api::session::use_api;
use crate::api::types::Page;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowCloseButton;
use crate::ui::sheet::ShowSheet;
use crate::views::format::format_noun_count;

pub type Choices = Vec<(String, String)>;

pub fn build_choices(options: &[(&str, &str)]) -> Choices {
    options
        .iter()
        .map(|(value, label)| (value.to_string(), label.to_string()))
        .collect()
}

pub fn use_match_label(noun: &'static str, path: ReadSignal<String>) -> String {
    let total = use_api(move || {
        let path = path();
        async move { fetch_json::<Page<serde_json::Value>>(&path).await }
    });
    let label = match &*total.read() {
        Some(Ok(page)) if page.meta.total_count() == 0 => format!("No {noun}s fit"),
        Some(Ok(page)) => format!("Show {}", format_noun_count(page.meta.total_count(), noun)),
        _ => format!("Show the {noun}s"),
    };
    label
}

fn format_filter_label(count: usize) -> String {
    match count {
        0 => "Filter".to_string(),
        count => format!("Filter ({count})"),
    }
}

#[component]
pub fn ShowFilterButton(onclick: EventHandler<()>, #[props(default)] count: usize) -> Element {
    let label = format_filter_label(count);
    rsx! {
        button { class: "h-12 shrink-0 cursor-pointer rounded-lg border border-foreground/40 px-5 text-base font-semibold text-foreground hover:bg-muted", onclick: move |_| onclick.call(()), "{label}" }
    }
}

#[component]
pub fn ShowFilterSheet(
    title: &'static str,
    label: String,
    on_save: EventHandler<()>,
    on_clear: EventHandler<()>,
    on_close: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        ShowSheet { label: title, place: SheetPlace::Side, on_close,
            div { class: "relative flex-1 space-y-8 overflow-y-auto px-5 py-6",
                div { class: "flex h-11 items-center justify-between",
                    h2 { class: "text-2xl font-bold tracking-tight text-foreground", "{title}" }
                    div { class: "flex items-center gap-4",
                        button { class: "h-11 cursor-pointer text-base font-semibold text-foreground", onclick: move |_| on_clear.call(()), "Clear" }
                        ShowCloseButton { on_close }
                    }
                }
                {children}
            }
            div { class: "border-t border-border px-5 pb-6 pt-3",
                button { class: "h-13 w-full cursor-pointer rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85", onclick: move |_| on_save.call(()), "{label}" }
            }
        }
    }
}

#[component]
pub fn ShowChoiceRow(
    title: &'static str,
    options: Choices,
    selected: String,
    on_pick: EventHandler<String>,
    #[props(default)] children: Element,
) -> Element {
    rsx! {
        div { class: "space-y-3",
            p { class: "text-base font-semibold text-foreground", "{title}" }
            div { class: "flex flex-wrap gap-2", role: "group", aria_label: title,
                for (value, label) in options {
                    button { key: "{value}", class: "h-11 flex-auto cursor-pointer whitespace-nowrap rounded-lg px-3 text-[0.9375rem] font-semibold transition-colors", class: if value == selected { "bg-primary text-primary-foreground" } else { "bg-muted text-foreground hover:bg-muted/70" },
                        aria_pressed: value == selected, onclick: move |_| on_pick.call(value.clone()), "{label}"
                    }
                }
            }
            p { class: "text-sm text-muted-foreground empty:hidden", {children} }
        }
    }
}

#[component]
pub fn ShowSortList(options: Choices, selected: String, on_pick: EventHandler<String>) -> Element {
    rsx! {
        div {
            p { class: "text-base font-semibold text-foreground", "Show first" }
            div { class: "divide-y divide-border", role: "group", aria_label: "Show first",
                for (value, label) in options {
                    button { key: "{value}", class: "flex h-14 w-full cursor-pointer items-center justify-between text-left text-base text-foreground", class: if value == selected { "font-semibold" },
                        aria_pressed: value == selected, onclick: { let value = value.clone(); move |_| on_pick.call(value.clone()) },
                        "{label}"
                        if value == selected { ShowIcon { name: IconName::Check, class: "size-5" } }
                    }
                }
            }
        }
    }
}
