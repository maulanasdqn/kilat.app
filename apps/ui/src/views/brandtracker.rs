use dioxus::prelude::*;

use crate::api::shop_types::ShopSummary;
use crate::ui::card::Card;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::pager::Pager;
use crate::views::load_state::ErrorText;
use crate::views::load_state::LoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::use_filter_controls;
use crate::views::paged_list::use_keyed_list;
use crate::views::paged_list::ListToolbar;
use crate::views::paged_list::RAW_KEY;
use crate::views::shop_card::ShopGrid;
use crate::views::shop_track::TrackForm;

const SHOPS_PATH: &str = "/shops";
const DEFAULT_VIEW: &str = "sort=recent&tracked=true";
const VIEWS: [(&str, &str); 4] = [
    ("sort=recent&tracked=true", "Last collected"),
    ("sort=launches&tracked=true", "New products"),
    ("sort=growth&tracked=true", "Growth"),
    ("sort=ads&tracked=true", "Ads"),
];

#[component]
pub fn Brandtracker() -> Element {
    let controls = use_filter_controls(DEFAULT_VIEW);
    let mut shops = use_keyed_list::<ShopSummary>(SHOPS_PATH.to_string(), RAW_KEY, controls);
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
