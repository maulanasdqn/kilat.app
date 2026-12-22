use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiTarget;
use crate::api::session::use_api;
use crate::api::types::CacheStats;
use crate::api::types::QueueStats;
use crate::ui::button::Button;
use crate::ui::button::ButtonVariant;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::stat_card::StatCard;
use crate::views::format::format_bytes;
use crate::views::format::format_count;
use crate::views::load_state::build_stat_value;
use crate::views::load_state::ErrorCard;

#[component]
pub fn Metrics() -> Element {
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
        PageHeader { title: "Metrics", description: "The job queue and the response cache. This page needs the admin key.",
            Button { variant: ButtonVariant::Outline, onclick: move |_| { queue.restart(); cache.restart(); },
                Icon { name: IconName::Refresh }
                "Refresh"
            }
        }
        if let Some(error) = error {
            ErrorCard { error }
        } else {
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4",
                StatCard { label: "Waiting", value: build_stat_value(queue_state.as_ref(), |stats| format_count(stats.pending)), icon: IconName::Clock, detail: "Jobs in the queue" }
                StatCard { label: "Running", value: build_stat_value(queue_state.as_ref(), |stats| format_count(stats.processing)), icon: IconName::Loader, detail: "Jobs that a worker holds" }
                StatCard { label: "Scheduled", value: build_stat_value(queue_state.as_ref(), |stats| format_count(stats.scheduled)), icon: IconName::ListChecks, detail: "Jobs for a later time" }
                StatCard { label: "Dead", value: build_stat_value(queue_state.as_ref(), |stats| format_count(stats.dead)), icon: IconName::CircleAlert, detail: "Jobs with no retries left" }
            }
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2",
                StatCard { label: "Cache entries", value: build_stat_value(cache_state.as_ref(), |stats| format_count(stats.keys)), icon: IconName::Server, detail: "Saved scrape results" }
                StatCard { label: "Cache memory", value: build_stat_value(cache_state.as_ref(), |stats| format_bytes(stats.memory_bytes)), icon: IconName::Activity, detail: "Memory that Redis uses for the cache" }
            }
        }
    }
}
