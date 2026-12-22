use dioxus::prelude::*;

use crate::browser::wait_for_millis;
use crate::sample::list_jobs;
use crate::sample::JobSample;
use crate::ui::button::Button;
use crate::ui::button::ButtonVariant;
use crate::ui::card::Card;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::segmented::SegmentOption;
use crate::ui::segmented::Segmented;
use crate::ui::toast::use_toasts;
use crate::views::job_row::JobTableRow;

const ALL_STATUSES: &str = "all";
const STATUS_FILTERS: [&str; 5] = [ALL_STATUSES, "completed", "running", "pending", "failed"];

fn filter_jobs(jobs: &[JobSample], status: &str, query: &str) -> Vec<JobSample> {
    let query = query.to_lowercase();
    jobs.iter()
        .filter(|job| status == ALL_STATUSES || job.status.as_label() == status)
        .filter(|job| query.is_empty() || job.url.contains(&query) || job.id.contains(&query))
        .cloned()
        .collect()
}

fn build_status_options(jobs: &[JobSample]) -> Vec<SegmentOption> {
    STATUS_FILTERS
        .iter()
        .map(|status| {
            let count = filter_jobs(jobs, status, "").len();
            SegmentOption {
                value: status.to_string(),
                label: format!("{status} {count}"),
            }
        })
        .collect()
}

#[component]
pub fn Jobs() -> Element {
    let jobs = list_jobs();
    let mut status = use_signal(|| ALL_STATUSES.to_string());
    let mut query = use_signal(String::new);
    let visible = filter_jobs(&jobs, &status(), &query());
    rsx! {
        PageHeader { title: "Jobs", description: "Each scrape request and its result.",
            RefreshButton {}
        }
        Card { class: "overflow-hidden",
            div { class: "flex flex-col gap-3 border-b border-border p-4 lg:flex-row lg:items-center lg:justify-between",
                Segmented { options: build_status_options(&jobs), selected: status(), on_select: move |value| status.set(value) }
                label { class: "flex h-9 items-center gap-2 rounded-md border border-border bg-background/60 px-3 text-sm focus-within:border-primary/50 lg:w-72",
                    Icon { name: IconName::Search, class: "text-muted-foreground" }
                    input {
                        class: "w-full bg-transparent outline-none placeholder:text-muted-foreground",
                        placeholder: "Search by URL or ID",
                        value: "{query}",
                        oninput: move |event| query.set(event.value()),
                    }
                }
            }
            if visible.is_empty() {
                EmptyState { icon: IconName::Inbox, title: "No jobs match", description: "Change the filter or the search text." }
            } else {
                JobTable { jobs: visible }
            }
        }
    }
}

#[component]
fn JobTable(jobs: Vec<JobSample>) -> Element {
    let head = "p-3 text-left text-xs font-medium uppercase tracking-wide text-muted-foreground";
    rsx! {
        div { class: "overflow-x-auto",
            table { class: "w-full text-sm",
                thead {
                    tr { class: "border-b border-border bg-muted/30",
                        th { class: head, "ID" }
                        th { class: head, "URL" }
                        th { class: head, "Status" }
                        th { class: "{head} hidden md:table-cell", "Duration" }
                        th { class: "{head} hidden sm:table-cell", "Created" }
                        th { class: head }
                    }
                }
                tbody {
                    for job in jobs {
                        JobTableRow { key: "{job.id}", job }
                    }
                }
            }
        }
    }
}

#[component]
fn RefreshButton() -> Element {
    let toasts = use_toasts();
    let mut is_loading = use_signal(|| false);
    let spin = if is_loading() { "animate-spin" } else { "" };
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            disabled: is_loading(),
            onclick: move |_| {
                is_loading.set(true);
                spawn(async move {
                    wait_for_millis(700).await;
                    is_loading.set(false);
                    toasts.show(IconName::Refresh, "The job list is up to date.");
                });
            },
            Icon { name: IconName::Refresh, class: "{spin}" }
            "Refresh"
        }
    }
}
