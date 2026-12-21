use dioxus::prelude::*;

use crate::route::Route;
use crate::ui::badge::Badge;
use crate::ui::badge::BadgeVariant;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;

struct JobRow {
    id: &'static str,
    url: &'static str,
    status: &'static str,
    created_at: &'static str,
}

fn build_sample_jobs() -> Vec<JobRow> {
    vec![
        JobRow {
            id: "job-001",
            url: "https://example.com",
            status: "completed",
            created_at: "2024-01-15 10:30",
        },
        JobRow {
            id: "job-002",
            url: "https://example.org/page",
            status: "running",
            created_at: "2024-01-15 11:00",
        },
        JobRow {
            id: "job-003",
            url: "https://test.dev/api",
            status: "failed",
            created_at: "2024-01-15 11:15",
        },
    ]
}

fn select_badge_variant(status: &str) -> BadgeVariant {
    match status {
        "completed" => BadgeVariant::Success,
        "running" => BadgeVariant::Warning,
        "failed" => BadgeVariant::Destructive,
        _ => BadgeVariant::Secondary,
    }
}

#[component]
pub fn Jobs() -> Element {
    let jobs = build_sample_jobs();

    rsx! {
        div { class: "space-y-6",
            h2 { class: "text-2xl font-bold text-foreground", "Jobs" }

            Card {
                CardHeader {
                    h3 { class: "text-lg font-semibold", "All Jobs" }
                }
                CardContent {
                    table { class: "w-full text-sm",
                        thead {
                            tr { class: "border-b border-border",
                                th { class: "text-left p-3 text-muted-foreground font-medium", "ID" }
                                th { class: "text-left p-3 text-muted-foreground font-medium", "URL" }
                                th { class: "text-left p-3 text-muted-foreground font-medium", "Status" }
                                th { class: "text-left p-3 text-muted-foreground font-medium", "Created" }
                            }
                        }
                        tbody {
                            for job in &jobs {
                                tr { class: "border-b border-border/50 hover:bg-muted/50",
                                    td { class: "p-3",
                                        Link {
                                            to: Route::JobDetail { id: job.id.to_string() },
                                            class: "text-primary hover:underline",
                                            "{job.id}"
                                        }
                                    }
                                    td { class: "p-3 text-foreground", "{job.url}" }
                                    td { class: "p-3",
                                        Badge { variant: select_badge_variant(job.status), "{job.status}" }
                                    }
                                    td { class: "p-3 text-muted-foreground", "{job.created_at}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
