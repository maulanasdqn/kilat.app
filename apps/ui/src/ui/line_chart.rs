use dioxus::prelude::*;

const CHART_WIDTH: f64 = 600.0;
const CHART_HEIGHT: f64 = 160.0;
const CHART_PADDING: f64 = 8.0;

pub struct ChartBox {
    pub width: f64,
    pub height: f64,
    pub padding: f64,
}

fn get_value_range(values: &[i64]) -> (f64, f64) {
    let lowest = values.iter().copied().min().unwrap_or(0) as f64;
    let highest = values.iter().copied().max().unwrap_or(0) as f64;
    (lowest, (highest - lowest).max(1.0))
}

pub fn build_line_values(values: &[i64]) -> Vec<i64> {
    match values {
        [single] => vec![*single, *single],
        _ => values.to_vec(),
    }
}

pub fn build_chart_points(values: &[i64], chart: &ChartBox) -> String {
    let inner_width = chart.width - chart.padding * 2.0;
    let inner_height = chart.height - chart.padding * 2.0;
    let (lowest, span) = get_value_range(values);
    let is_flat = values.iter().all(|value| Some(value) == values.first());
    let step = inner_width / (values.len().max(2) - 1) as f64;
    values
        .iter()
        .enumerate()
        .map(|(position, value)| {
            let x = chart.padding + step * position as f64;
            let ratio = if is_flat {
                0.5
            } else {
                (*value as f64 - lowest) / span
            };
            let y = chart.padding + inner_height * (1.0 - ratio);
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[component]
pub fn ShowLineChart(values: Vec<i64>, #[props(default)] class: String) -> Element {
    let chart = ChartBox {
        width: CHART_WIDTH,
        height: CHART_HEIGHT,
        padding: CHART_PADDING,
    };
    let points = build_chart_points(&build_line_values(&values), &chart);
    let floor = CHART_HEIGHT - CHART_PADDING;
    let area = format!(
        "{CHART_PADDING},{floor} {points} {},{floor}",
        CHART_WIDTH - CHART_PADDING
    );
    rsx! {
        svg { class: "h-40 w-full {class}", view_box: "0 0 {CHART_WIDTH} {CHART_HEIGHT}", preserve_aspect_ratio: "none",
            polygon { points: "{area}", class: "fill-primary/10" }
            polyline { points: "{points}", fill: "none", class: "stroke-primary", stroke_width: "2", vector_effect: "non-scaling-stroke", stroke_linejoin: "round" }
        }
    }
}

#[cfg(test)]
#[path = "line_chart_tests.rs"]
mod tests;
