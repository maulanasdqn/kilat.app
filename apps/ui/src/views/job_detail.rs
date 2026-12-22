use dioxus::prelude::*;

use crate::browser::copy_to_clipboard;
use crate::route::Route;
use crate::sample::find_job;
use crate::sample::JobStatus;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::job_row::JobStatusBadge;

#[component]
pub fn JobDetail(id: String) -> Element {
    let Some(job) = find_job(&id) else {
        return rsx! {
            BackLink {}
            Card { EmptyState { icon: IconName::CircleAlert, title: "Job not found", description: "No job has the ID {id}." } }
        };
    };
    let seconds = job.duration_millis as f32 / 1000.0;
    rsx! {
        BackLink {}
        div { class: "flex flex-wrap items-center gap-3 animate-in fade-in duration-300",
            h1 { class: "font-mono text-2xl font-semibold tracking-tight", "{job.id}" }
            JobStatusBadge { status: job.status }
            CopyButton { text: job.id.to_string() }
        }
        div { class: "grid grid-cols-1 gap-4 lg:grid-cols-5",
            Card { class: "lg:col-span-2",
                CardHeader { h3 { class: "font-semibold", "Details" } }
                CardContent { class: "space-y-1",
                    DetailRow { icon: IconName::Globe, label: "URL", value: job.url.to_string() }
                    DetailRow { icon: IconName::Users, label: "Tenant", value: job.tenant.to_string() }
                    DetailRow { icon: IconName::Clock, label: "Created", value: job.created_at.to_string() }
                    DetailRow { icon: IconName::Activity, label: "Duration", value: format!("{seconds:.1} s") }
                }
            }
            Card { class: "lg:col-span-3",
                CardHeader { h3 { class: "font-semibold", "Timeline" } }
                CardContent { Timeline { is_failed: job.status == JobStatus::Failed } }
            }
        }
    }
}

#[component]
fn BackLink() -> Element {
    rsx! {
        Link { to: Route::Jobs {}, class: "inline-flex items-center gap-1.5 text-sm text-muted-foreground transition-colors hover:text-foreground",
            Icon { name: IconName::ArrowLeft }
            "Back to jobs"
        }
    }
}

#[component]
fn CopyButton(text: String) -> Element {
    let toasts = use_toasts();
    let mut is_copied = use_signal(|| false);
    let icon = if is_copied() {
        IconName::Check
    } else {
        IconName::Copy
    };
    rsx! {
        button {
            class: "grid size-8 place-items-center rounded-lg border border-border text-muted-foreground transition-colors hover:bg-muted hover:text-foreground",
            title: "Copy",
            onclick: move |_| {
                copy_to_clipboard(&text);
                is_copied.set(true);
                toasts.show(IconName::Copy, "Copied to the clipboard.");
            },
            Icon { name: icon, class: "size-3.5" }
        }
    }
}

#[component]
fn DetailRow(icon: IconName, label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "flex items-center gap-3 rounded-md p-2.5 transition-colors hover:bg-muted/60",
            div { class: "grid size-8 place-items-center text-muted-foreground", Icon { name: icon } }
            div { class: "min-w-0",
                p { class: "text-xs text-muted-foreground", "{label}" }
                p { class: "truncate text-sm font-medium text-foreground", "{value}" }
            }
        }
    }
}

#[component]
fn Timeline(is_failed: bool) -> Element {
    let (last_icon, last_text) = if is_failed {
        (IconName::CircleAlert, "The page did not answer in 30 s")
    } else {
        (IconName::CircleCheck, "Saved the result")
    };
    rsx! {
        ol { class: "relative space-y-5 border-l border-border pl-6",
            TimelineStep { icon: IconName::Play, text: "Started the scrape", time: "10:30:01" }
            TimelineStep { icon: IconName::Server, text: "Connected through Jakarta Mobile", time: "10:30:01" }
            TimelineStep { icon: IconName::Globe, text: "Loaded the page", time: "10:30:02" }
            TimelineStep { icon: last_icon, text: last_text, time: "10:30:03" }
        }
    }
}

#[component]
fn TimelineStep(icon: IconName, text: &'static str, time: &'static str) -> Element {
    rsx! {
        li { class: "relative",
            span { class: "absolute -left-[37px] grid size-6 place-items-center rounded-full border border-border bg-card text-primary",
                Icon { name: icon, class: "size-3" }
            }
            p { class: "text-sm text-foreground", "{text}" }
            p { class: "font-mono text-xs text-muted-foreground", "{time}" }
        }
    }
}
