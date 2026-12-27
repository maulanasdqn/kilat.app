use dioxus::prelude::*;

use super::chart::ShowTrendChart;
use crate::views::dates::format_date;

const MONTH_LETTERS: usize = 3;
const EMPTY_CHART: &str =
    "grid h-56 place-items-center rounded-xl border border-dashed border-border \
    px-6 text-center text-sm text-muted-foreground";

#[derive(Clone, Debug, PartialEq)]
pub struct ChartLine {
    pub values: Vec<i64>,
    pub days: Vec<String>,
}

pub fn format_short_day(moment: &str) -> String {
    let day = format_date(moment).unwrap_or_default();
    let mut words = day.split_whitespace();
    let month: String = words
        .next()
        .unwrap_or_default()
        .chars()
        .take(MONTH_LETTERS)
        .collect();
    let rest: Vec<&str> = words.collect();
    format!("{month} {}", rest.join(" ")).trim().to_string()
}

fn find_change_look(change: i64) -> &'static str {
    if change > 0 {
        "text-success"
    } else {
        "text-destructive"
    }
}

#[component]
pub fn ShowTrendMetric(
    label: &'static str,
    value: String,
    #[props(default)] change: Option<i64>,
    is_charted: bool,
    on_pick: EventHandler<()>,
) -> Element {
    let line = if is_charted {
        "border-primary"
    } else {
        "border-transparent hover:border-border"
    };
    let dot = if is_charted {
        "bg-primary"
    } else {
        "bg-muted-foreground/50"
    };
    rsx! {
        button {
            r#type: "button",
            role: "tab",
            aria_selected: is_charted,
            class: "flex min-w-0 flex-1 cursor-pointer flex-col gap-1 border-b-2 pb-3 text-left {line}",
            onclick: move |_| on_pick.call(()),
            span { class: "flex items-center gap-2 text-xs font-medium text-foreground",
                span { class: "size-2 rounded-full {dot}" }
                "{label}"
            }
            span { class: "flex items-baseline gap-2",
                span { class: "text-base font-semibold tabular-nums text-foreground", "{value}" }
                if let Some(change) = change.filter(|change| *change != 0) {
                    span { class: "text-xs tabular-nums {find_change_look(change)}", "{change:+}" }
                }
            }
        }
    }
}

#[component]
pub fn ShowChartOrText(line: Option<ChartLine>, empty: &'static str) -> Element {
    match line.filter(|line| !line.values.is_empty()) {
        Some(line) => rsx! { ShowTrendChart { values: line.values, days: line.days } },
        None => rsx! { p { class: EMPTY_CHART, "{empty}" } },
    }
}
