use dioxus::prelude::*;

use super::chart::ShowTrendChart;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shop_types::ShopSnapshot;
use crate::api::shop_types::ShopSummary;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::dates::format_date;
use crate::views::format::format_count;
use crate::views::format::format_limit_count;
use crate::views::shop_history::list_changes;
use crate::views::shop_place::PANEL;

const MONTH_LETTERS: usize = 3;

fn format_short_day(captured_at: &str) -> String {
    let day = format_date(captured_at).unwrap_or_default();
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
fn ShowTrendMetric(
    label: &'static str,
    value: String,
    change: Option<i64>,
    is_charted: bool,
) -> Element {
    let line = if is_charted {
        "border-primary"
    } else {
        "border-transparent"
    };
    rsx! {
        div { class: "flex min-w-0 flex-1 flex-col gap-1 border-b-2 pb-3 {line}",
            span { class: "flex items-center gap-2 text-sm text-muted-foreground",
                span { class: if is_charted { "size-2 rounded-full bg-primary" } else { "size-2 rounded-full bg-muted-foreground/50" } }
                "{label}"
            }
            span { class: "flex items-baseline gap-2",
                span { class: "text-2xl font-semibold tabular-nums tracking-tight text-foreground", "{value}" }
                if let Some(change) = change.filter(|change| *change != 0) {
                    span { class: "text-sm font-semibold tabular-nums {find_change_look(change)}", "{change:+}" }
                }
            }
        }
    }
}

#[component]
pub fn ShowProductTrend(shop: ShopSummary) -> Element {
    let path = format!("/shops/{}/history", shop.id);
    let history = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<Vec<ShopSnapshot>>(&path).await }
    });
    let found = history.read().clone().and_then(Result::ok);
    let points = list_changes(&found.unwrap_or_default());
    let products = shop
        .product_count
        .map_or_else(|| "-".to_string(), format_count);
    rsx! {
        section { class: PANEL,
            div { class: "flex items-center gap-2 text-base font-semibold text-foreground",
                ShowIcon { name: IconName::ShoppingBag, class: "size-4 text-muted-foreground" }
                h2 { "Products over time" }
            }
            div { class: "flex gap-6",
                ShowTrendMetric { label: "Products", value: products, change: shop.product_change, is_charted: true }
                ShowTrendMetric { label: "New in 30 days", value: format_limit_count(shop.launch_count), change: None, is_charted: false }
            }
            if points.is_empty() {
                p { class: "grid h-56 place-items-center rounded-xl border border-dashed border-border px-6 text-center text-sm text-muted-foreground", "The line shows after kilat sees the number of products change" }
            } else {
                ShowTrendChart {
                    values: points.iter().map(|(count, _)| *count).collect::<Vec<_>>(),
                    days: points.iter().map(|(_, day)| format_short_day(day)).collect::<Vec<_>>(),
                }
            }
        }
    }
}
