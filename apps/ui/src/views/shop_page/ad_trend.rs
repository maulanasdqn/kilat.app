use dioxus::prelude::*;

use super::carousel::ShowPanelTitle;
use super::carousel::PANEL;
use super::metric::format_short_day;
use super::metric::ChartLine;
use super::metric::ShowChartOrText;
use super::metric::ShowTrendMetric;
use crate::api::shop_figures::AdWeek;
use crate::api::shop_figures::ShopFigures;
use crate::ui::icon::IconName;
use crate::views::format::format_count;

#[derive(Clone, Copy, PartialEq, Eq)]
enum AdMetric {
    Live,
    Started,
}

fn build_ad_line(weeks: &[AdWeek], read: fn(&AdWeek) -> i64) -> Option<ChartLine> {
    let has_ads = weeks.iter().any(|week| read(week) > 0);
    has_ads.then(|| ChartLine {
        values: weeks.iter().map(read).collect(),
        days: weeks
            .iter()
            .map(|week| format_short_day(&week.week_start))
            .collect(),
    })
}

#[component]
pub fn ShowAdTrend(figures: Option<ShopFigures>) -> Element {
    let mut metric = use_signal(|| AdMetric::Live);
    let weeks = figures.unwrap_or_default().ad_weeks;
    let live_now = weeks.last().map_or(0, |week| week.live_count);
    let started: i64 = weeks.iter().map(|week| week.started_count).sum();
    let read: fn(&AdWeek) -> i64 = match metric() {
        AdMetric::Live => |week| week.live_count,
        AdMetric::Started => |week| week.started_count,
    };
    rsx! {
        section { class: PANEL,
            ShowPanelTitle { icon: IconName::Megaphone, title: "Ads each week" }
            div { role: "tablist", class: "flex gap-6",
                ShowTrendMetric { label: "Live this week", value: format_count(live_now), is_charted: metric() == AdMetric::Live, on_pick: move |()| metric.set(AdMetric::Live) }
                ShowTrendMetric { label: "New in 12 weeks", value: format_count(started), is_charted: metric() == AdMetric::Started, on_pick: move |()| metric.set(AdMetric::Started) }
            }
            ShowChartOrText { line: build_ad_line(&weeks, read), empty: "kilat found no ad of this shop in the last 12 weeks" }
        }
    }
}
