use dioxus::prelude::*;

const SPARK_WIDTH: f32 = 100.0;
const SPARK_HEIGHT: f32 = 32.0;

fn build_spark_points(values: &[u32]) -> String {
    let highest = values.iter().copied().max().unwrap_or(1).max(1) as f32;
    let step = SPARK_WIDTH / (values.len().max(2) - 1) as f32;
    values
        .iter()
        .enumerate()
        .map(|(position, value)| {
            let left = position as f32 * step;
            let top = SPARK_HEIGHT - (*value as f32 / highest) * (SPARK_HEIGHT - 4.0) - 2.0;
            format!("{left:.1},{top:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[component]
pub fn Sparkline(values: Vec<u32>, #[props(default)] class: String) -> Element {
    let points = build_spark_points(&values);
    rsx! {
        svg {
            class: "h-10 w-full overflow-visible {class}",
            view_box: "0 0 100 32",
            preserve_aspect_ratio: "none",
            polyline {
                points: "{points}",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                vector_effect: "non-scaling-stroke",
            }
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct BarPoint {
    pub label: String,
    pub value: u32,
}

#[component]
pub fn BarChart(points: Vec<BarPoint>, #[props(default)] unit: String) -> Element {
    let highest = points
        .iter()
        .map(|point| point.value)
        .max()
        .unwrap_or(1)
        .max(1);
    rsx! {
        div { class: "flex h-56 items-end gap-1 border-b border-border",
            for point in points {
                Bar { key: "{point.label}", height_percent: point.value * 100 / highest, point: point.clone(), unit: unit.clone() }
            }
        }
    }
}

#[component]
fn Bar(point: BarPoint, height_percent: u32, unit: String) -> Element {
    rsx! {
        div { class: "group relative flex h-full flex-1 flex-col justify-end",
            div { class: "pointer-events-none absolute -top-9 left-1/2 z-10 -translate-x-1/2 whitespace-nowrap rounded-md bg-foreground px-2 py-1 text-[11px] font-medium text-background opacity-0 transition-opacity group-hover:opacity-100",
                "{point.label} · {point.value}{unit}"
            }
            div {
                class: "w-full rounded-t-sm bg-foreground/20 transition-colors duration-150 group-hover:bg-foreground/70",
                style: "height: {height_percent}%; min-height: 4px;",
            }
        }
    }
}
