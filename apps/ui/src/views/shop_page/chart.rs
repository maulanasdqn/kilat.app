use dioxus::prelude::*;

use crate::ui::line_chart::build_line_values;
use crate::ui::line_chart::list_chart_points;
use crate::ui::line_chart::ChartBox;
use crate::views::format::format_count;

const CHART_SIZE: f64 = 100.0;
const CHART_PADDING: f64 = 8.0;
const MOST_DOT_LABELS: usize = 8;
const AXIS: &str = "text-xs tabular-nums text-muted-foreground";

fn build_box() -> ChartBox {
    ChartBox {
        width: CHART_SIZE,
        height: CHART_SIZE,
        padding: CHART_PADDING,
    }
}

fn list_axis_values(values: &[i64]) -> [i64; 3] {
    let lowest = values.iter().copied().min().unwrap_or_default();
    let highest = values.iter().copied().max().unwrap_or_default();
    [highest, lowest + (highest - lowest) / 2, lowest]
}

fn list_day_labels(days: &[String]) -> Vec<String> {
    let middle = days.len() / 2;
    let picked = [
        days.first(),
        days.get(middle).filter(|_| days.len() > 2),
        days.last(),
    ];
    let mut labels: Vec<String> = picked.into_iter().flatten().cloned().collect();
    labels.dedup();
    labels
}

fn build_area(points: &[(f64, f64)]) -> String {
    let floor = CHART_SIZE - CHART_PADDING;
    let line = points.iter().map(|(x, y)| format!("{x:.2},{y:.2}"));
    let first = points.first().map_or(CHART_PADDING, |point| point.0);
    let last = points.last().map_or(CHART_SIZE, |point| point.0);
    let body: Vec<String> = line.collect();
    format!("{first:.2},{floor} {} {last:.2},{floor}", body.join(" "))
}

#[component]
pub fn ShowTrendChart(values: Vec<i64>, days: Vec<String>) -> Element {
    let values = build_line_values(&values);
    let points = list_chart_points(&values, &build_box());
    let line: Vec<String> = points
        .iter()
        .map(|(x, y)| format!("{x:.2},{y:.2}"))
        .collect();
    let has_labels = values.len() <= MOST_DOT_LABELS;
    rsx! {
        div { class: "flex gap-3",
            div { class: "flex h-56 shrink-0 flex-col justify-between py-3 text-right {AXIS}",
                for value in list_axis_values(&values) {
                    span { "{format_count(value)}" }
                }
            }
            div { class: "flex min-w-0 flex-1 flex-col gap-2",
                div { class: "relative h-56",
                    div { class: "absolute inset-0 flex flex-col justify-between py-[8%]",
                        for _ in 0..3 {
                            div { class: "border-t border-dashed border-border" }
                        }
                    }
                    svg { class: "absolute inset-0 size-full overflow-visible", view_box: "0 0 100 100", preserve_aspect_ratio: "none",
                        polygon { points: "{build_area(&points)}", class: "fill-primary/10" }
                        polyline { points: "{line.join(\" \")}", fill: "none", class: "stroke-primary", stroke_width: "2", vector_effect: "non-scaling-stroke", stroke_linejoin: "round" }
                    }
                    for (position, (x, y)) in points.iter().enumerate() {
                        ShowChartDot { key: "{position}", x: *x, y: *y, label: has_labels.then(|| format_count(values[position])) }
                    }
                }
                div { class: "flex justify-between {AXIS}",
                    for day in list_day_labels(&days) {
                        span { "{day}" }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowChartDot(x: f64, y: f64, label: Option<String>) -> Element {
    rsx! {
        div { class: "absolute -translate-x-1/2 -translate-y-1/2", style: "left: {x:.2}%; top: {y:.2}%;",
            if let Some(label) = label {
                span { class: "absolute bottom-3 left-1/2 -translate-x-1/2 whitespace-nowrap text-xs font-semibold tabular-nums text-primary", "{label}" }
            }
            div { class: "size-2.5 rounded-full border-2 border-primary bg-background" }
        }
    }
}
