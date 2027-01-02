use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::ApiError;
use crate::api::look_types::SearchState;
use crate::api::types::CollectRequest;
use crate::api::types::CollectView;
use crate::browser::wait_for_millis;
use crate::route::Route;
use crate::ui::card::ShowCard;
use crate::ui::empty_state::ShowEmptyState;
use crate::ui::icon::IconName;
use crate::views::collect::AD_SOURCE_END;
use crate::views::format::format_noun_count;
use crate::views::list_query::ListQuery;
use crate::views::paged_list::encode_query_value;

const POLL_MILLIS: u32 = 2_000;

fn build_state_path(body: &CollectRequest) -> String {
    let query = encode_query_value(&body.query);
    let country = body.country.clone().unwrap_or_default();
    format!(
        "/collect?source={}&query={query}&country={country}",
        body.source
    )
}

pub async fn watch_collection(body: &CollectRequest) -> Result<CollectView, ApiError> {
    let mut view = send_json::<_, CollectView>("/collect", body).await?;
    let path = build_state_path(body);
    while view.state == SearchState::Running {
        wait_for_millis(POLL_MILLIS).await;
        view = fetch_json(&path).await?;
    }
    Ok(view)
}

fn build_result_route(view: &CollectView) -> Route {
    let list = ListQuery {
        extra: "min_days=0".to_string(),
        ..ListQuery::default()
    };
    match view.source.as_str() {
        "shopify" => Route::Shops {
            list: ListQuery::default(),
        },
        source if source.ends_with(AD_SOURCE_END) => Route::Ads { list },
        _ => Route::Products {
            list: ListQuery::default(),
        },
    }
}

fn format_outcome(view: &CollectView) -> (String, &'static str) {
    match view.state {
        SearchState::Waiting => (
            "The site did not open".to_string(),
            "kilat tries again in 10 minutes.",
        ),
        SearchState::Failed => (
            "The site did not open today".to_string(),
            "The next daily list looks one more time.",
        ),
        SearchState::Closed => (
            "This source is off".to_string(),
            "kilat does not read this source now.",
        ),
        SearchState::Empty => (
            "The site returned no rows".to_string(),
            "Try another keyword or domain.",
        ),
        SearchState::Running | SearchState::Found => {
            let count = format_noun_count(view.row_count, "row");
            (format!("Saved {count}"), "The rows are in the lists now.")
        }
    }
}

#[component]
pub fn ShowCollectResult(response: CollectView) -> Element {
    let (title, description) = format_outcome(&response);
    let is_saved = response.state == SearchState::Found;
    rsx! {
        ShowCard {
            ShowEmptyState { icon: IconName::Inbox, title, description }
            if is_saved {
                div { class: "flex justify-center pb-10",
                    Link { to: build_result_route(&response), class: "inline-flex h-11 items-center rounded-md bg-primary px-5 text-sm font-medium text-primary-foreground hover:bg-primary/85", "See the list" }
                }
            }
        }
    }
}
