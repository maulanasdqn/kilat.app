use dioxus::prelude::*;

use crate::api::types::Job;
use crate::route::Route;
use crate::ui::badge::Badge;
use crate::ui::badge::BadgeVariant;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::views::format::format_seconds;
use crate::views::format::format_time;

fn select_variant(status: &str) -> BadgeVariant {
    match status {
        "completed" => BadgeVariant::Success,
        "failed" | "dead" => BadgeVariant::Destructive,
        "pending" | "scheduled" => BadgeVariant::Warning,
        _ => BadgeVariant::Default,
    }
}

#[component]
pub fn JobStatusBadge(status: String) -> Element {
    let is_pulsing = status == "running";
    rsx! {
        Badge { variant: select_variant(&status), has_dot: true, is_pulsing, "{status}" }
    }
}

pub fn build_duration(job: &Job) -> String {
    job.result.as_ref().map_or_else(
        || "-".to_string(),
        |result| format_seconds(result.elapsed_ms),
    )
}

pub fn build_short_id(id: &str) -> String {
    id.chars().take(8).collect()
}

#[component]
pub fn JobTableRow(job: Job) -> Element {
    let navigator = use_navigator();
    let target = Route::JobDetail { id: job.id.clone() };
    rsx! {
        tr {
            class: "group cursor-pointer border-b border-border/60 transition-colors hover:bg-muted/60",
            onclick: move |_| {
                navigator.push(target.clone());
            },
            td { class: "p-3 font-mono text-xs text-muted-foreground", "{build_short_id(&job.id)}" }
            td { class: "p-3",
                div { class: "flex items-center gap-2",
                    Icon { name: IconName::Globe, class: "text-muted-foreground" }
                    span { class: "max-w-md truncate text-foreground", title: "{job.request.url}", "{job.request.url}" }
                }
            }
            td { class: "p-3", JobStatusBadge { status: job.status.clone() } }
            td { class: "hidden p-3 tabular-nums text-muted-foreground md:table-cell", "{build_duration(&job)}" }
            td { class: "hidden p-3 text-muted-foreground sm:table-cell", "{format_time(&job.created_at)}" }
            td { class: "p-3 text-right",
                Icon { name: IconName::ChevronRight, class: "ml-auto text-muted-foreground transition-transform group-hover:translate-x-1" }
            }
        }
    }
}
