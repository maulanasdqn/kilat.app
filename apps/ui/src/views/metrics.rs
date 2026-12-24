use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiTarget;
use crate::api::session::use_api;
use crate::api::types::CacheStats;
use crate::api::types::QueueStats;
use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::page_header::ShowPageHeader;
use crate::ui::stat_card::ShowStatCard;
use crate::views::format::format_bytes;
use crate::views::format::format_count;
use crate::views::load_state::build_stat_value;
use crate::views::load_state::ShowErrorCard;

#[component]
pub fn ShowMetrics() -> Element {
    let mut queue = use_api(|connection| {
        fetch_json::<QueueStats>(ApiTarget::build_admin_target(
            connection,
            "/admin/queue/stats",
        ))
    });
    let mut cache = use_api(|connection| {
        fetch_json::<CacheStats>(ApiTarget::build_admin_target(connection, "/admin/cache"))
    });
    let error = match &*queue.read() {
        Some(Err(error)) => Some(error.clone()),
        _ => None,
    };
    let queue_state = queue.read().clone();
    let cache_state = cache.read().clone();
    rsx! {
        ShowPageHeader { title: "Metrics", description: "The job queue and the response cache. This page needs the admin key.",
            ShowButton { variant: ButtonVariant::Outline, onclick: move |_| { queue.restart(); cache.restart(); },
                ShowIcon { name: IconName::Refresh }
                "Refresh"
            }
        }
        if let Some(error) = error {
            ShowErrorCard { error }
        } else {
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4",
                ShowStatCard { label: "Waiting", value: build_stat_value(queue_state.as_ref(), |stats| format_count(stats.pending)), icon: IconName::Clock, detail: "Jobs in the queue" }
                ShowStatCard { label: "Running", value: build_stat_value(queue_state.as_ref(), |stats| format_count(stats.processing)), icon: IconName::Loader, detail: "Jobs that a worker holds" }
                ShowStatCard { label: "Scheduled", value: build_stat_value(queue_state.as_ref(), |stats| format_count(stats.scheduled)), icon: IconName::ListChecks, detail: "Jobs for a later time" }
                ShowStatCard { label: "Dead", value: build_stat_value(queue_state.as_ref(), |stats| format_count(stats.dead)), icon: IconName::CircleAlert, detail: "Jobs with no retries left" }
            }
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2",
                ShowStatCard { label: "Cache entries", value: build_stat_value(cache_state.as_ref(), |stats| format_count(stats.keys)), icon: IconName::Server, detail: "Saved scrape results" }
                ShowStatCard { label: "Cache size", value: build_stat_value(cache_state.as_ref(), |stats| format_bytes(stats.size_bytes)), icon: IconName::Activity, detail: "Size of the saved results in SurrealDB" }
            }
        }
    }
}
