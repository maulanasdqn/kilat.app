use dioxus::prelude::*;

use crate::api::shop_types::ShopSummary;
use crate::route::Route;
use crate::ui::card::Card;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::pager::Pager;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::use_list_scroll;
use crate::views::list_address::ListStart;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ErrorText;
use crate::views::load_state::LoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::build_sort_view;
use crate::views::paged_list::use_viewed_list;
use crate::views::paged_list::ListToolbar;
use crate::views::shop_card::ShopGrid;
use crate::views::shop_track::TrackForm;

const SHOPS_PATH: &str = "/shops";
const DEFAULT_VIEW: &str = "recent";
const VIEWS: [(&str, &str); 4] = [
    ("recent", "Last collected"),
    ("launches", "New products"),
    ("growth", "Growth"),
    ("ads", "Ads"),
];

fn build_tracked_view(view: &str) -> String {
    format!("{}&tracked=true", build_sort_view(view))
}

#[component]
pub fn Brandtracker(list: ListQuery) -> Element {
    let controls = use_address_controls(
        &list,
        ListStart {
            view: DEFAULT_VIEW,
            extra: "",
            build_route: |list| Route::Brandtracker { list },
        },
    );
    let mut shops =
        use_viewed_list::<ShopSummary>(SHOPS_PATH.to_string(), build_tracked_view, controls);
    use_list_scroll(shops.read().is_some());
    let is_loading = matches!(shops.state()(), UseResourceState::Pending);
    rsx! {
        PageHeader { title: "Brandtracker", description: "Shops that kilat collects every day. Add a Shopify shop to track its new products and ads." }
        Card { class: "overflow-hidden",
            TrackForm { on_tracked: move |_| shops.restart() }
            ListToolbar { options: build_options(&VIEWS), controls, placeholder: "Search tracked shops", is_loading }
            match &*shops.read() {
                None => rsx! { LoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    EmptyState { icon: IconName::Bookmark, title: "No tracked shops", description: "Write a Shopify domain above to track a shop." }
                },
                Some(Ok(page)) => rsx! {
                    div { class: "p-4", ShopGrid { key: "{page.pagination.page}", shops: page.data.clone() } }
                    Pager { pagination: page.pagination.clone(), noun: "shops", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}
