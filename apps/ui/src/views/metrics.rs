use dioxus::prelude::*;

use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::chart::BarChart;
use crate::ui::chart::BarPoint;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::segmented::SegmentOption;
use crate::ui::segmented::Segmented;
use crate::ui::stat_card::StatCard;

#[derive(Clone, PartialEq)]
struct RangeSample {
    total_jobs: &'static str,
    success_rate: &'static str,
    duration: &'static str,
    labels: &'static [&'static str],
    values: &'static [u32],
}

fn find_range(range: &str) -> RangeSample {
    match range {
        "7d" => RangeSample {
            total_jobs: "8,904",
            success_rate: "96.1%",
            duration: "1.9 s",
            labels: &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
            values: &[1120, 1310, 1290, 1405, 1520, 1080, 1179],
        },
        "30d" => RangeSample {
            total_jobs: "36,218",
            success_rate: "95.4%",
            duration: "2.0 s",
            labels: &["W1", "W2", "W3", "W4"],
            values: &[8120, 8840, 9360, 9898],
        },
        _ => RangeSample {
            total_jobs: "1,247",
            success_rate: "96.8%",
            duration: "1.8 s",
            labels: &["00:00", "04:00", "08:00", "12:00", "16:00", "20:00"],
            values: &[142, 98, 286, 410, 196, 115],
        },
    }
}

fn build_points(sample: &RangeSample) -> Vec<BarPoint> {
    sample
        .labels
        .iter()
        .zip(sample.values)
        .map(|(label, value)| BarPoint {
            label: label.to_string(),
            value: *value,
        })
        .collect()
}

fn build_range_options() -> Vec<SegmentOption> {
    [("24h", "24 hours"), ("7d", "7 days"), ("30d", "30 days")]
        .iter()
        .map(|(value, label)| SegmentOption {
            value: value.to_string(),
            label: label.to_string(),
        })
        .collect()
}

#[component]
pub fn Metrics() -> Element {
    let mut range = use_signal(|| "24h".to_string());
    let sample = find_range(&range());
    rsx! {
        PageHeader { title: "Metrics", description: "The volume, the success rate and the speed of the scrapes.",
            Segmented { options: build_range_options(), selected: range(), on_select: move |value| range.set(value) }
        }
        div { class: "grid grid-cols-1 gap-4 md:grid-cols-3",
            StatCard { label: "Total jobs", value: sample.total_jobs, icon: IconName::ListChecks, trend_percent: 12.4, series: sample.values.to_vec() }
            StatCard { label: "Success rate", value: sample.success_rate, icon: IconName::CircleCheck, trend_percent: 0.8 }
            StatCard { label: "Avg duration", value: sample.duration, icon: IconName::Clock, trend_percent: -3.1, is_lower_better: true }
        }
        div { class: "grid grid-cols-1 gap-4 lg:grid-cols-3",
            Card { class: "lg:col-span-2",
                CardHeader { h3 { class: "font-semibold", "Jobs over time" } }
                CardContent { BarChart { points: build_points(&sample), unit: " jobs" } }
            }
            Card {
                CardHeader { h3 { class: "font-semibold", "Errors by kind" } }
                CardContent { class: "space-y-4",
                    ErrorShare { label: "Timeout", percent: 48 }
                    ErrorShare { label: "Blocked by site", percent: 27 }
                    ErrorShare { label: "Proxy failure", percent: 16 }
                    ErrorShare { label: "Bad selector", percent: 9 }
                }
            }
        }
    }
}

#[component]
fn ErrorShare(label: &'static str, percent: u32) -> Element {
    rsx! {
        div { class: "group space-y-1.5",
            div { class: "flex justify-between text-sm",
                span { class: "text-foreground", "{label}" }
                span { class: "text-muted-foreground group-hover:text-foreground", "{percent}%" }
            }
            div { class: "h-2 overflow-hidden rounded-full bg-muted",
                div { class: "h-full rounded-full bg-foreground/60 transition-all duration-500", style: "width: {percent}%" }
            }
        }
    }
}
