use dioxus::prelude::*;

use super::ad_countries::ShowAdCountries;
use super::carousel::ShowPanelTitle;
use super::carousel::PANEL;
use super::metric::format_known;
use super::metric::format_short_day;
use super::metric::ChartLine;
use super::metric::ShowChartOrText;
use super::metric::ShowTrendMetric;
use crate::api::shop_figures::AdWeek;
use crate::api::shop_figures::ShopFigures;
use crate::ui::icon::IconName;
use crate::views::dates::format_moment;

const ALL_WEEKS: usize = 12;

#[derive(Clone, Copy, PartialEq, Eq)]
enum AdMetric {
    Live,
    Started,
}

fn build_ad_line(weeks: &[AdWeek], read: fn(&AdWeek) -> i64) -> Option<ChartLine> {
    let has_line = weeks.len() > 1 && weeks.iter().any(|week| read(week) > 0);
    has_line.then(|| ChartLine {
        values: weeks.iter().map(read).collect(),
        days: weeks
            .iter()
            .map(|week| format_short_day(&week.week_start))
            .collect(),
    })
}

fn format_week_label(count: usize) -> String {
    match count {
        0 => format!("New in {ALL_WEEKS} weeks"),
        1 => "New this week".to_string(),
        count => format!("New in {count} weeks"),
    }
}

fn format_since(figures: &ShopFigures) -> Option<String> {
    let day = format_moment(figures.ads_since.as_deref()?)?;
    (figures.ad_weeks.len() < ALL_WEEKS)
        .then(|| format!("kilat first saw an ad of this shop {day}"))
}

fn format_empty(since: Option<String>, weeks: &[AdWeek]) -> String {
    let has_live = weeks.iter().any(|week| week.live_count > 0);
    match since {
        Some(since) => format!("{since}. The line starts next week"),
        None if has_live => format!("No new ad started in these {} weeks", weeks.len()),
        None => format!("kilat found no ad of this shop in the last {ALL_WEEKS} weeks"),
    }
}

#[component]
pub fn ShowAdTrend(figures: Option<ShopFigures>) -> Element {
    let mut metric = use_signal(|| AdMetric::Live);
    let known = figures.as_ref().filter(|found| found.ads_since.is_some());
    let live_now = format_known(known, |figures| {
        figures.ad_weeks.last().map_or(0, |week| week.live_count)
    });
    let started = format_known(known, |figures| {
        figures.ad_weeks.iter().map(|week| week.started_count).sum()
    });
    let figures = figures.unwrap_or_default();
    let since = format_since(&figures);
    let countries = figures.ad_countries.clone();
    let weeks = figures.ad_weeks;
    let line_since = since.clone().filter(|_| weeks.len() > 1);
    let empty = format_empty(since.filter(|_| weeks.len() == 1), &weeks);
    let read: fn(&AdWeek) -> i64 = match metric() {
        AdMetric::Live => |week| week.live_count,
        AdMetric::Started => |week| week.started_count,
    };
    rsx! {
        section { class: PANEL,
            ShowPanelTitle { icon: IconName::Megaphone, title: "Ads each week" }
            div { role: "tablist", class: "flex gap-6",
                ShowTrendMetric { label: "Live this week", value: live_now, is_charted: metric() == AdMetric::Live, on_pick: move |()| metric.set(AdMetric::Live) }
                ShowTrendMetric { label: format_week_label(weeks.len()), value: started, is_charted: metric() == AdMetric::Started, on_pick: move |()| metric.set(AdMetric::Started) }
            }
            ShowChartOrText { line: build_ad_line(&weeks, read), empty }
            if let Some(since) = line_since {
                p { class: "text-[0.9375rem] text-muted-foreground", "{since}" }
            }
            ShowAdCountries { countries }
        }
    }
}

#[cfg(test)]
#[path = "ad_trend_tests.rs"]
mod tests;
