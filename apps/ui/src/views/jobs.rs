use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiTarget;
use crate::api::session::use_session;
use crate::api::types::Job;
use crate::api::types::JobPage;
use crate::ui::button::Button;
use crate::ui::button::ButtonSize;
use crate::ui::button::ButtonVariant;
use crate::ui::card::Card;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::segmented::SegmentOption;
use crate::ui::segmented::Segmented;
use crate::views::job_row::JobTableRow;
use crate::views::load_state::ErrorCard;
use crate::views::load_state::LoadingCard;

const ALL_STATUSES: &str = "all";
const STATUS_FILTERS: [&str; 6] = [
    ALL_STATUSES,
    "completed",
    "running",
    "pending",
    "failed",
    "dead",
];
const JOBS_PER_PAGE: i64 = 25;

fn build_jobs_path(status: &str, page: i64) -> String {
    let filter = if status == ALL_STATUSES {
        String::new()
    } else {
        format!("&status={status}")
    };
    format!("/jobs?page={page}&per_page={JOBS_PER_PAGE}{filter}")
}

fn build_status_options() -> Vec<SegmentOption> {
    STATUS_FILTERS
        .iter()
        .map(|status| SegmentOption {
            value: status.to_string(),
            label: status.to_string(),
        })
        .collect()
}

#[component]
pub fn Jobs() -> Element {
    let session = use_session();
    let mut status = use_signal(|| ALL_STATUSES.to_string());
    let mut page = use_signal(|| 1_i64);
    let mut jobs = use_resource(move || {
        let loaded = (session.connection)();
        let path = build_jobs_path(&status(), page());
        async move {
            match loaded {
                Some(connection) => {
                    fetch_json::<JobPage>(ApiTarget::build_tenant_target(connection, &path)).await
                }
                None => std::future::pending().await,
            }
        }
    });
    rsx! {
        PageHeader { title: "Jobs", description: "Each scrape request and its result.",
            Button { variant: ButtonVariant::Outline, onclick: move |_| jobs.restart(),
                Icon { name: IconName::Refresh }
                "Refresh"
            }
        }
        Card { class: "p-4",
            Segmented { options: build_status_options(), selected: status(), on_select: move |value| { status.set(value); page.set(1); } }
        }
        match &*jobs.read() {
            None => rsx! { LoadingCard {} },
            Some(Err(error)) => rsx! { ErrorCard { error: error.clone() } },
            Some(Ok(result)) => rsx! { JobPageView { result: result.clone(), page } },
        }
    }
}

#[component]
fn JobPageView(result: JobPage, page: Signal<i64>) -> Element {
    let details = result.pagination.clone();
    let last_page = details.total_pages.max(1);
    rsx! {
        Card { class: "overflow-hidden",
            if result.data.is_empty() {
                EmptyState { icon: IconName::Inbox, title: "No jobs", description: "Run a scrape or a collection to make a job." }
            } else {
                JobTable { jobs: result.data.clone() }
            }
            div { class: "flex items-center justify-between border-t border-border p-3 text-xs text-muted-foreground",
                span { "{details.total} jobs, page {details.page} of {last_page}" }
                div { class: "flex gap-2",
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Small, disabled: details.page <= 1, onclick: move |_| page.set(page() - 1),
                        Icon { name: IconName::ChevronLeft, class: "size-3.5" }
                        "Back"
                    }
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Small, disabled: details.page >= last_page, onclick: move |_| page.set(page() + 1),
                        "Next"
                        Icon { name: IconName::ChevronRight, class: "size-3.5" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn JobTable(jobs: Vec<Job>) -> Element {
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
