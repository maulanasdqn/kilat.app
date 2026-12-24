use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiTarget;
use crate::api::session::use_api;
use crate::api::types::Job;
use crate::api::types::ScrapeResult;
use crate::browser::copy_to_clipboard;
use crate::route::Route;
use crate::ui::card::ShowCard;
use crate::ui::card::ShowCardContent;
use crate::ui::card::ShowCardHeader;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::toast::use_toasts;
use crate::views::format::format_bytes;
use crate::views::format::format_seconds;
use crate::views::format::format_time;
use crate::views::html_viewer::ShowHtmlViewer;
use crate::views::job_row::build_duration;
use crate::views::job_row::ShowJobStatusBadge;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowLoadingCard;

const SHOWN_JSON_CHARS: usize = 20_000;

fn build_extracted_text(result: &ScrapeResult) -> String {
    let text = serde_json::to_string_pretty(&result.extracted).unwrap_or_default();
    if text.len() <= SHOWN_JSON_CHARS {
        return text;
    }
    let cut: String = text.chars().take(SHOWN_JSON_CHARS).collect();
    format!("{cut}\n... (cut, {} characters in total)", text.len())
}

#[component]
pub fn ShowJobDetail(id: String) -> Element {
    let path = format!("/jobs/{id}");
    let job = use_api(move |connection| {
        let path = path.clone();
        async move { fetch_json::<Job>(ApiTarget::build_tenant_target(connection, &path)).await }
    });
    rsx! {
        ShowBackLink {}
        match &*job.read() {
            None => rsx! { ShowLoadingCard {} },
            Some(Err(error)) => rsx! { ShowErrorCard { error: error.clone() } },
            Some(Ok(found)) => rsx! { ShowJobView { job: found.clone() } },
        }
    }
}

#[component]
fn ShowJobView(job: Job) -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center gap-3 animate-in fade-in duration-300",
            h1 { class: "font-mono text-xl font-semibold tracking-tight", "{job.id}" }
            ShowJobStatusBadge { status: job.status.clone() }
            ShowCopyButton { text: job.id.clone() }
        }
        div { class: "grid grid-cols-1 gap-4 lg:grid-cols-5",
            ShowJobDetails { job: job.clone() }
            div { class: "space-y-4 lg:col-span-3",
                if let Some(error) = job.error.clone() {
                    ShowCard { class: "p-4 text-sm text-destructive", "{error}" }
                }
                if let Some(result) = job.result.clone() {
                    ShowResultCard { result: result.clone() }
                    if let Some(html) = result.html {
                        ShowCard { class: "motion-page overflow-hidden",
                            ShowCardHeader { h3 { class: "font-semibold", "Raw HTML" } }
                            ShowCardContent { ShowHtmlViewer { html } }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowJobDetails(job: Job) -> Element {
    let attempts = format!("{} of {}", job.attempts, job.max_retries + 1);
    let finished = job
        .completed_at
        .as_deref()
        .map_or_else(|| "-".to_string(), format_time);
    rsx! {
        ShowCard { class: "lg:col-span-2",
            ShowCardHeader { h3 { class: "font-semibold", "Details" } }
            ShowCardContent { class: "space-y-1",
                ShowDetailRow { icon: IconName::Globe, label: "URL", value: job.request.url.clone() }
                ShowDetailRow { icon: IconName::Clock, label: "Created", value: format_time(&job.created_at) }
                ShowDetailRow { icon: IconName::CircleCheck, label: "Finished", value: finished }
                ShowDetailRow { icon: IconName::Activity, label: "Duration", value: build_duration(&job) }
                ShowDetailRow { icon: IconName::Refresh, label: "Attempts", value: attempts }
                ShowDetailRow { icon: IconName::Users, label: "Browser profile", value: job.profile_name.clone().unwrap_or_default() }
            }
        }
    }
}

#[component]
fn ShowResultCard(result: ScrapeResult) -> Element {
    let blocked = if result.blocked { "yes" } else { "no" };
    let summary = format!(
        "HTTP {} · {} · {} · blocked: {blocked}",
        result.http_status,
        format_bytes(result.html_length),
        format_seconds(result.elapsed_ms)
    );
    rsx! {
        ShowCard { class: "overflow-hidden",
            ShowCardHeader {
                h3 { class: "font-semibold", "Result" }
                span { class: "text-xs text-muted-foreground", "{summary}" }
            }
            ShowCardContent { class: "space-y-3",
                p { class: "truncate text-xs text-muted-foreground", "Final URL: {result.final_url}" }
                if let Some(image) = result.screenshot_base64.clone() {
                    img { class: "w-full rounded-md border border-border", src: "data:image/png;base64,{image}", alt: "Screenshot of the page" }
                }
                pre { class: "max-h-[32rem] overflow-auto rounded-md border border-border bg-background/80 p-4 font-mono text-xs leading-relaxed",
                    "{build_extracted_text(&result)}"
                }
            }
        }
    }
}

#[component]
fn ShowBackLink() -> Element {
    rsx! {
        Link { to: Route::Jobs {}, class: "inline-flex items-center gap-1.5 text-sm text-muted-foreground transition-colors hover:text-foreground",
            ShowIcon { name: IconName::ArrowLeft }
            "Back to jobs"
        }
    }
}

#[component]
fn ShowCopyButton(text: String) -> Element {
    let toasts = use_toasts();
    rsx! {
        button {
            class: "grid size-8 place-items-center rounded-lg border border-border text-muted-foreground transition-colors hover:bg-muted hover:text-foreground",
            title: "Copy",
            onclick: move |_| {
                copy_to_clipboard(&text);
                toasts.show(IconName::Copy, "Copied to the clipboard.");
            },
            ShowIcon { name: IconName::Copy, class: "size-3.5" }
        }
    }
}

#[component]
fn ShowDetailRow(icon: IconName, label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "flex items-center gap-3 rounded-md p-2.5 transition-colors hover:bg-muted/60",
            div { class: "grid size-8 place-items-center text-muted-foreground", ShowIcon { name: icon } }
            div { class: "min-w-0",
                p { class: "text-xs text-muted-foreground", "{label}" }
                p { class: "truncate text-sm font-medium text-foreground", title: "{value}", "{value}" }
            }
        }
    }
}
