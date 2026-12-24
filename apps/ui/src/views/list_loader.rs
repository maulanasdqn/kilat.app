use std::future::pending;

use dioxus::prelude::*;
use serde::de::DeserializeOwned;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::session::use_api;
use crate::api::types::Page;
use crate::browser::wait_for_millis;
use crate::views::paged_list::build_controls_path;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ViewReader;

const SEARCH_DELAY_MILLIS: u32 = 300;

pub fn use_viewed_list<T>(
    base: String,
    read_view: ViewReader,
    controls: ListControls,
) -> Resource<Result<Page<T>, ApiError>>
where
    T: DeserializeOwned + 'static,
{
    use_path_list(controls, move || {
        Some(build_controls_path(&base, read_view, &controls))
    })
}

pub fn use_path_list<T>(
    controls: ListControls,
    build_path: impl Fn() -> Option<String> + 'static,
) -> Resource<Result<Page<T>, ApiError>>
where
    T: DeserializeOwned + 'static,
{
    use_api(move || {
        let has_search = !(controls.search)().trim().is_empty();
        let path = build_path();
        async move {
            let Some(path) = path else {
                return pending().await;
            };
            if has_search {
                wait_for_millis(SEARCH_DELAY_MILLIS).await;
            }
            fetch_json::<Page<T>>(&path).await
        }
    })
}
