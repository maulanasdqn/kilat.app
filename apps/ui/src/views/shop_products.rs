use dioxus::prelude::*;

use crate::api::types::Product;
use crate::ui::card::ShowCard;
use crate::ui::empty_state::ShowEmptyState;
use crate::ui::icon::IconName;
use crate::ui::pager::ShowPager;
use crate::views::list_loader::use_viewed_list;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::build_sort_view;
use crate::views::paged_list::use_filter_controls;
use crate::views::paged_list::ShowListToolbar;
use crate::views::product_grid::ShowProductGrid;

const DEFAULT_SORT: &str = "rank";
const SORT_FILTERS: [(&str, &str); 4] = [
    ("rank", "Best sellers"),
    ("newest", "Newest"),
    ("price_high", "Price high"),
    ("price_low", "Price low"),
];

#[component]
pub fn ShowShopProducts(id: String) -> Element {
    let controls = use_filter_controls(DEFAULT_SORT);
    let products =
        use_viewed_list::<Product>(format!("/shops/{id}/products"), build_sort_view, controls);
    let is_loading = matches!(products.state()(), UseResourceState::Pending);
    rsx! {
        ShowCard { class: "overflow-hidden",
            ShowListToolbar { options: build_options(&SORT_FILTERS), controls, placeholder: "Search by title", is_loading }
            match &*products.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ShowErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    ShowEmptyState { icon: IconName::ShoppingBag, title: "No products", description: "Change the search." }
                },
                Some(Ok(page)) => rsx! {
                    div { class: "p-4", ShowProductGrid { key: "{page.pagination.page}", products: page.data.clone(), has_rank: true } }
                    ShowPager { pagination: page.pagination.clone(), noun: "products", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}
