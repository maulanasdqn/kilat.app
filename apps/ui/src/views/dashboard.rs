use dioxus::prelude::*;

use crate::route::Route;
use crate::sample::list_hourly_jobs;
use crate::sample::list_jobs;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::chart::BarChart;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::stat_card::StatCard;
use crate::views::job_row::JobStatusBadge;

#[component]
pub fn Dashboard() -> Element {
    rsx! {
        PageHeader { title: "Overview", description: "Scrape jobs, tracked products and results for the last 24 hours.",
            OverviewActions {}
        }
        div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4",
            StatCard { label: "Jobs today", value: "1,247", icon: IconName::ListChecks, trend_percent: 12.4, series: vec![8, 12, 10, 16, 14, 20, 24] }
            StatCard { label: "Products tracked", value: "3,582", icon: IconName::Inbox, trend_percent: 8.1, series: vec![20, 22, 21, 26, 28, 27, 31] }
            StatCard { label: "Success rate", value: "96.8%", icon: IconName::CircleCheck, trend_percent: 1.2, series: vec![90, 92, 94, 93, 95, 96, 97] }
            StatCard { label: "Avg duration", value: "1.8 s", icon: IconName::Clock, trend_percent: -4.3, is_lower_better: true, series: vec![24, 22, 23, 20, 19, 18, 18] }
        }
        div { class: "grid grid-cols-1 gap-4 xl:grid-cols-3",
            Card { class: "xl:col-span-2",
                CardHeader {
                    div {
                        h3 { class: "font-semibold", "Jobs per hour" }
                        p { class: "text-xs text-muted-foreground", "Point at a bar to see the count." }
                    }
                    span { class: "text-xs text-muted-foreground", "Last 24 h" }
                }
                CardContent { BarChart { points: list_hourly_jobs(), unit: " jobs" } }
            }
            RecentJobs {}
        }
    }
}

#[component]
fn OverviewActions() -> Element {
    let link = "inline-flex h-8 items-center gap-1.5 rounded-md px-3 text-sm font-medium transition-colors";
    rsx! {
        Link { to: Route::Metrics {}, class: "{link} border border-border hover:bg-muted",
            Icon { name: IconName::BarChart, class: "size-3.5" }
            "Metrics"
        }
        Link { to: Route::Playground {}, class: "{link} bg-primary text-primary-foreground hover:bg-primary/85",
            Icon { name: IconName::Play, class: "size-3.5 fill-current" }
            "Run a scrape"
        }
    }
}

#[component]
fn RecentJobs() -> Element {
    let jobs: Vec<_> = list_jobs().into_iter().take(5).collect();
    rsx! {
        Card {
            CardHeader {
                h3 { class: "font-semibold", "Recent jobs" }
                Link { to: Route::Jobs {}, class: "inline-flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground",
                    "View all"
                    Icon { name: IconName::ArrowRight, class: "size-3.5" }
                }
            }
            CardContent { class: "space-y-1",
                for job in jobs {
                    Link {
                        key: "{job.id}",
                        to: Route::JobDetail { id: job.id.to_string() },
                        class: "flex items-center gap-3 rounded-md p-2.5 transition-colors hover:bg-muted",
                        Icon { name: IconName::Globe, class: "text-muted-foreground" }
                        div { class: "min-w-0 flex-1",
                            p { class: "truncate text-sm text-foreground", "{job.url}" }
                            p { class: "text-xs text-muted-foreground", "{job.created_at}" }
                        }
                        JobStatusBadge { status: job.status }
                    }
                }
            }
        }
    }
}
