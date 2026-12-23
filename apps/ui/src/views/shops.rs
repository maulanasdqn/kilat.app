use dioxus::prelude::*;

use crate::api::types::ShopSummary;
use crate::ui::button::Button;
use crate::ui::button::ButtonVariant;
use crate::ui::card::Card;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::pager::Pager;
use crate::views::load_state::ErrorText;
use crate::views::load_state::LoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::use_filter_controls;
use crate::views::paged_list::use_keyed_list;
use crate::views::paged_list::ListToolbar;
use crate::views::shop_card::ShopGrid;

const SHOPS_PATH: &str = "/shops";
const SORT_KEY: &str = "sort";
const DEFAULT_SORT: &str = "growth";
const SORT_FILTERS: [(&str, &str); 4] = [
    ("growth", "Growth"),
    ("launches", "New products"),
    ("products", "Most products"),
    ("recent", "Recent"),
];

#[component]
pub fn Shops() -> Element {
    let controls = use_filter_controls(DEFAULT_SORT);
    let mut shops = use_keyed_list::<ShopSummary>(SHOPS_PATH.to_string(), SORT_KEY, controls);
    let is_loading = matches!(shops.state()(), UseResourceState::Pending);
    rsx! {
        PageHeader { title: "Shops", description: "Shopify stores that kilat watches, with new products and growth in the last 30 days.",
            Button { variant: ButtonVariant::Outline, onclick: move |_| shops.restart(),
                Icon { name: IconName::Refresh, class: if is_loading { "animate-spin" } else { "" } }
                "Refresh"
            }
        }
        Card { class: "overflow-hidden",
            ListToolbar { options: build_options(&SORT_FILTERS), controls, placeholder: "Search by name or domain", is_loading }
            match &*shops.read() {
                None => rsx! { LoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    EmptyState { icon: IconName::Store, title: "No shops", description: "Change the search, or collect a Shopify store on the Collect page." }
                },
                Some(Ok(page)) => rsx! {
                    div { class: if is_loading { "p-4 opacity-60 transition-opacity" } else { "p-4 transition-opacity" },
                        ShopGrid { key: "{page.pagination.page}", shops: page.data.clone() }
                    }
                    Pager { pagination: page.pagination.clone(), noun: "shops", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}
