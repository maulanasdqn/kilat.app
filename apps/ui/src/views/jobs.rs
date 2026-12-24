use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiTarget;
use crate::api::session::use_session;
use crate::api::types::Job;
use crate::api::types::JobPage;
use crate::browser::scroll_main_to_top;
use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::ui::card::ShowCard;
use crate::ui::empty_state::ShowEmptyState;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::page_header::ShowPageHeader;
use crate::ui::pager::ShowPager;
use crate::ui::segmented::SegmentOption;
use crate::ui::segmented::ShowSegmented;
use crate::views::job_row::ShowJobTableRow;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowLoadingCard;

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
pub fn ShowJobs() -> Element {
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
        ShowPageHeader { title: "Jobs", description: "Each scrape request and its result.",
            ShowButton { variant: ButtonVariant::Outline, onclick: move |_| jobs.restart(),
                ShowIcon { name: IconName::Refresh }
                "Refresh"
            }
        }
        ShowCard { class: "p-4",
            ShowSegmented { options: build_status_options(), selected: status(), on_select: move |value| { status.set(value); page.set(1); } }
        }
        match &*jobs.read() {
            None => rsx! { ShowLoadingCard {} },
            Some(Err(error)) => rsx! { ShowErrorCard { error: error.clone() } },
            Some(Ok(result)) => rsx! { ShowJobPageView { result: result.clone(), page } },
        }
    }
}

#[component]
fn ShowJobPageView(result: JobPage, mut page: Signal<i64>) -> Element {
    rsx! {
        ShowCard { class: "overflow-hidden",
            if result.data.is_empty() {
                ShowEmptyState { icon: IconName::Inbox, title: "No jobs", description: "Run a scrape or a collection to make a job." }
            } else {
                ShowJobTable { jobs: result.data.clone() }
            }
            ShowPager { pagination: result.pagination.clone(), noun: "jobs", on_change: move |target| { page.set(target); scroll_main_to_top(); } }
        }
    }
}

#[component]
pub fn ShowJobTable(jobs: Vec<Job>) -> Element {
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
                tbody { class: "motion-stagger",
                    for job in jobs {
                        ShowJobTableRow { key: "{job.id}", job }
                    }
                }
            }
        }
    }
}
