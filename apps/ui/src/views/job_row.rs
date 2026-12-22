use dioxus::prelude::*;

use crate::route::Route;
use crate::sample::JobSample;
use crate::sample::JobStatus;
use crate::ui::badge::Badge;
use crate::ui::badge::BadgeVariant;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;

fn select_variant(status: JobStatus) -> BadgeVariant {
    match status {
        JobStatus::Completed => BadgeVariant::Success,
        JobStatus::Running => BadgeVariant::Default,
        JobStatus::Failed => BadgeVariant::Destructive,
        JobStatus::Pending => BadgeVariant::Warning,
    }
}

#[component]
pub fn JobStatusBadge(status: JobStatus) -> Element {
    let is_pulsing = status == JobStatus::Running;
    rsx! {
        Badge { variant: select_variant(status), has_dot: true, is_pulsing, "{status.as_label()}" }
    }
}

#[component]
pub fn JobTableRow(job: JobSample) -> Element {
    let navigator = use_navigator();
    let target = Route::JobDetail {
        id: job.id.to_string(),
    };
    let seconds = job.duration_millis as f32 / 1000.0;
    rsx! {
        tr {
            class: "group cursor-pointer border-b border-border/60 transition-colors hover:bg-muted/60",
            onclick: move |_| {
                navigator.push(target.clone());
            },
            td { class: "p-3 font-mono text-xs text-muted-foreground", "{job.id}" }
            td { class: "p-3",
                div { class: "flex items-center gap-2",
                    Icon { name: IconName::Globe, class: "text-muted-foreground" }
                    span { class: "max-w-xs truncate text-foreground", "{job.url}" }
                }
            }
            td { class: "p-3", JobStatusBadge { status: job.status } }
            td { class: "hidden p-3 text-muted-foreground md:table-cell", "{seconds:.1} s" }
            td { class: "hidden p-3 text-muted-foreground sm:table-cell", "{job.created_at}" }
            td { class: "p-3 text-right",
                Icon { name: IconName::ChevronRight, class: "ml-auto text-muted-foreground transition-transform group-hover:translate-x-1" }
            }
        }
    }
}
