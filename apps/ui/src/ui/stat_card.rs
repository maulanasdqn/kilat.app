use dioxus::prelude::*;

use crate::ui::card::Card;
use crate::ui::chart::Sparkline;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;

#[component]
pub fn StatCard(
    label: String,
    value: String,
    icon: IconName,
    #[props(default)] trend_percent: f32,
    #[props(default)] series: Vec<u32>,
    #[props(default)] is_lower_better: bool,
) -> Element {
    rsx! {
        Card { class: "p-4",
            div { class: "flex items-center gap-2 text-xs text-muted-foreground",
                Icon { name: icon, class: "size-3.5" }
                "{label}"
            }
            div { class: "mt-3 flex items-end justify-between gap-4",
                div {
                    p { class: "text-2xl font-semibold tabular-nums tracking-tight text-foreground", "{value}" }
                    TrendText { trend_percent, is_lower_better }
                }
                if !series.is_empty() {
                    div { class: "w-20 text-muted-foreground", Sparkline { values: series } }
                }
            }
        }
    }
}

#[component]
fn TrendText(trend_percent: f32, is_lower_better: bool) -> Element {
    let is_rising = trend_percent >= 0.0;
    let is_good = is_rising != is_lower_better;
    let tone = if is_good {
        "text-success"
    } else {
        "text-destructive"
    };
    let sign = if is_rising { "+" } else { "−" };
    let magnitude = trend_percent.abs();
    rsx! {
        p { class: "mt-1 text-xs tabular-nums text-muted-foreground",
            span { class: "{tone}", "{sign}{magnitude:.1}%" }
            " vs last week"
        }
    }
}
