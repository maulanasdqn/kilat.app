use dioxus::prelude::*;

use super::carousel::ShowPanelTitle;
use super::carousel::PANEL;
use super::metric::format_known;
use super::metric::format_short_day;
use super::metric::ChartLine;
use super::metric::ShowChartOrText;
use super::metric::ShowTrendMetric;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shop_figures::ShopFigures;
use crate::api::shop_types::ShopSnapshot;
use crate::api::shop_types::ShopSummary;
use crate::ui::icon::IconName;
use crate::views::format::format_count;
use crate::views::shop_history::list_changes;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProductMetric {
    Count,
    Weekly,
}

fn build_count_line(history: &[ShopSnapshot]) -> Option<ChartLine> {
    let points = list_changes(history);
    (!points.is_empty()).then(|| ChartLine {
        values: points.iter().map(|(count, _)| *count).collect(),
        days: points
            .iter()
            .map(|(_, day)| format_short_day(day))
            .collect(),
    })
}

fn build_weekly_line(figures: &ShopFigures) -> Option<ChartLine> {
    let weeks = &figures.launch_weeks;
    let has_launches = weeks.iter().any(|week| week.count > 0);
    has_launches.then(|| ChartLine {
        values: weeks.iter().map(|week| week.count).collect(),
        days: weeks
            .iter()
            .map(|week| format_short_day(&week.week_start))
            .collect(),
    })
}

#[component]
pub fn ShowProductTrend(shop: ShopSummary, figures: Option<ShopFigures>) -> Element {
    let mut metric = use_signal(|| ProductMetric::Count);
    let path = format!("/shops/{}/history", shop.id);
    let history = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<Vec<ShopSnapshot>>(&path).await }
    });
    let history = history
        .read()
        .clone()
        .and_then(Result::ok)
        .unwrap_or_default();
    let weekly_total = format_known(figures.as_ref(), |figures| {
        figures.launch_weeks.iter().map(|week| week.count).sum()
    });
    let figures = figures.unwrap_or_default();
    let (line, empty) = match metric() {
        ProductMetric::Count => (
            build_count_line(&history),
            "The line shows after kilat sees the number of products change",
        ),
        ProductMetric::Weekly => (
            build_weekly_line(&figures),
            "kilat found no new product in the last 12 weeks",
        ),
    };
    rsx! {
        section { class: PANEL,
            ShowPanelTitle { icon: IconName::ShoppingBag, title: "Products" }
            div { role: "tablist", class: "flex gap-6",
                ShowTrendMetric { label: "Products", value: shop.product_count.map_or_else(|| "-".to_string(), format_count), change: shop.product_change, is_charted: metric() == ProductMetric::Count, on_pick: move |()| metric.set(ProductMetric::Count) }
                ShowTrendMetric { label: "New in 12 weeks", value: weekly_total, is_charted: metric() == ProductMetric::Weekly, on_pick: move |()| metric.set(ProductMetric::Weekly) }
            }
            ShowChartOrText { line, empty: empty.to_string() }
        }
    }
}
