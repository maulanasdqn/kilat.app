use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shop_types::ShopSnapshot;
use crate::ui::card::ShowCard;
use crate::ui::card::ShowCardContent;
use crate::ui::card::ShowCardHeader;
use crate::ui::line_chart::ShowLineChart;
use crate::views::dates::format_date;
use crate::views::format::format_count;
use crate::views::format::format_noun_count;

type ChartPoint = (i64, String);

pub fn list_changes(snapshots: &[ShopSnapshot]) -> Vec<ChartPoint> {
    let known = snapshots
        .iter()
        .filter_map(|row| Some((row.product_count?, row.captured_at.clone())));
    let points: Vec<ChartPoint> = known.collect();
    let has_change = points.windows(2).any(|pair| pair[0].0 != pair[1].0);
    if has_change {
        return points;
    }
    Vec::new()
}

#[component]
pub fn ShowHistoryChart(id: String) -> Element {
    let path = format!("/shops/{id}/history");
    let history = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<Vec<ShopSnapshot>>(&path).await }
    });
    let found = history.read().clone().and_then(Result::ok);
    let points = list_changes(&found.unwrap_or_default());
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return rsx! {};
    };
    let values: Vec<i64> = points.iter().map(|(count, _)| *count).collect();
    let lowest = values.iter().copied().min().unwrap_or_default();
    rsx! {
        ShowCard {
            ShowCardHeader {
                h2 { class: "text-xl font-bold text-foreground", "Number of products" }
            }
            ShowCardContent {
                ShowLineChart { values }
                div { class: "mt-2 flex flex-wrap justify-between gap-x-4 gap-y-1 text-sm text-muted-foreground",
                    span { "{format_chart_point(first)}" }
                    span { "{format_chart_point(last)}" }
                }
                if lowest > 0 {
                    p { class: "mt-1 text-sm text-muted-foreground", "The line starts at {format_count(lowest)} products, not at 0." }
                }
            }
        }
    }
}

fn format_chart_point((count, captured_at): &ChartPoint) -> String {
    let day = format_date(captured_at).unwrap_or_default();
    format!("{day}: {}", format_noun_count(*count, "product"))
}

#[cfg(test)]
#[path = "shop_history_tests.rs"]
mod tests;
