use dioxus::prelude::*;

use crate::api::types::Product;
use crate::ui::card::Card;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::IconName;
use crate::ui::pager::Pager;
use crate::views::list_loader::use_viewed_list;
use crate::views::load_state::ErrorText;
use crate::views::load_state::LoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::build_sort_view;
use crate::views::paged_list::use_filter_controls;
use crate::views::paged_list::ListToolbar;
use crate::views::product_grid::ProductGrid;

const DEFAULT_SORT: &str = "rank";
const SORT_FILTERS: [(&str, &str); 4] = [
    ("rank", "Best sellers"),
    ("newest", "Newest"),
    ("price_high", "Price high"),
    ("price_low", "Price low"),
];

#[component]
pub fn ShopProducts(id: String) -> Element {
    let controls = use_filter_controls(DEFAULT_SORT);
    let products =
        use_viewed_list::<Product>(format!("/shops/{id}/products"), build_sort_view, controls);
    let is_loading = matches!(products.state()(), UseResourceState::Pending);
    rsx! {
        Card { class: "overflow-hidden",
            ListToolbar { options: build_options(&SORT_FILTERS), controls, placeholder: "Search by title", is_loading }
            match &*products.read() {
                None => rsx! { LoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    EmptyState { icon: IconName::ShoppingBag, title: "No products", description: "Change the search." }
                },
                Some(Ok(page)) => rsx! {
                    div { class: "p-4", ProductGrid { key: "{page.pagination.page}", products: page.data.clone(), has_rank: true } }
                    Pager { pagination: page.pagination.clone(), noun: "products", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}
