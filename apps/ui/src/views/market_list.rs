use std::future::pending;

use dioxus::prelude::*;
use serde::de::DeserializeOwned;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::session::use_api;
use crate::api::types::Page;
use crate::views::list_loader::use_path_list;
use crate::views::market::add_view;
use crate::views::market::use_market;
use crate::views::paged_list::build_controls_path;
use crate::views::paged_list::build_source_view;
use crate::views::paged_list::ListControls;

pub fn use_market_list<T>(
    base: &'static str,
    controls: ListControls,
    is_limited: fn(&str) -> bool,
) -> Resource<Result<Page<T>, ApiError>>
where
    T: DeserializeOwned + 'static,
{
    let market = use_market();
    use_path_list(controls, move || {
        let path = build_controls_path(base, build_source_view, &controls);
        if !is_limited(&(controls.extra)()) {
            return Some(path);
        }
        market.find_view().map(|view| add_view(&path, &view))
    })
}

pub fn use_market_page<T>(
    build_path: impl Fn() -> String + 'static,
) -> Resource<Result<Page<T>, ApiError>>
where
    T: DeserializeOwned + 'static,
{
    let market = use_market();
    use_api(move || {
        let path = build_path();
        let view = market.find_view();
        async move {
            let Some(view) = view else {
                return pending().await;
            };
            fetch_json::<Page<T>>(&add_view(&path, &view)).await
        }
    })
}
