use dioxus::prelude::*;

use crate::api::shop_types::ShopSummary;
use crate::ui::card::ShowCard;
use crate::ui::empty_state::ShowEmptyState;
use crate::ui::icon::IconName;
use crate::ui::page_header::ShowPageHeader;
use crate::ui::pager::ShowPager;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::use_filter_controls;
use crate::views::paged_list::use_keyed_list;
use crate::views::paged_list::ShowListToolbar;
use crate::views::paged_list::RAW_KEY;
use crate::views::shop_card::ShowShopGrid;
use crate::views::shop_track::ShowTrackForm;

const SHOPS_PATH: &str = "/shops";
const DEFAULT_VIEW: &str = "sort=recent&tracked=true";
const VIEWS: [(&str, &str); 4] = [
    ("sort=recent&tracked=true", "Last collected"),
    ("sort=launches&tracked=true", "New products"),
    ("sort=growth&tracked=true", "Growth"),
    ("sort=ads&tracked=true", "Ads"),
];

#[component]
pub fn ShowBrandtracker() -> Element {
    let controls = use_filter_controls(DEFAULT_VIEW);
    let mut shops = use_keyed_list::<ShopSummary>(SHOPS_PATH.to_string(), RAW_KEY, controls);
    let is_loading = matches!(shops.state()(), UseResourceState::Pending);
    rsx! {
        ShowPageHeader { title: "Brandtracker", description: "Shops that kilat collects every day. Add a Shopify shop to track its new products and ads." }
        ShowCard { class: "overflow-hidden",
            ShowTrackForm { on_tracked: move |_| shops.restart() }
            ShowListToolbar { options: build_options(&VIEWS), controls, placeholder: "Search tracked shops", is_loading }
            match &*shops.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ShowErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    ShowEmptyState { icon: IconName::Bookmark, title: "No tracked shops", description: "Write a Shopify domain above to track a shop." }
                },
                Some(Ok(page)) => rsx! {
                    div { class: "p-4", ShowShopGrid { key: "{page.pagination.page}", shops: page.data.clone() } }
                    ShowPager { pagination: page.pagination.clone(), noun: "shops", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}
