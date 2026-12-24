use dioxus::prelude::*;

use crate::api::shop_types::ShopSummary;
use crate::route::Route;
use crate::ui::button::Button;
use crate::ui::button::ButtonVariant;
use crate::ui::card::Card;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::pager::Pager;
use crate::views::explorer_tabs::ExplorerHeader;
use crate::views::export_button::build_export_path;
use crate::views::export_button::ExportButton;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::use_list_scroll;
use crate::views::list_address::ListStart;
use crate::views::list_query::find_extra_value;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ErrorText;
use crate::views::load_state::LoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::build_sort_view;
use crate::views::paged_list::encode_query_value;
use crate::views::paged_list::use_viewed_list;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ListToolbar;
use crate::views::shop_card::ShopGrid;

const SHOPS_PATH: &str = "/shops";
const NEW_SHOPS: &str = "new";
const DEFAULT_PRESET: &str = "growth";
const PRESETS: [(&str, &str); 5] = [
    ("growth", "Top scaling"),
    (NEW_SHOPS, "New shops"),
    ("ads", "Ad leaders"),
    ("products", "Most products"),
    ("recent", "Last collected"),
];

pub fn build_shop_view(view: &str) -> String {
    match view {
        NEW_SHOPS => "sort=launches&opened_within_days=365".to_string(),
        sort => build_sort_view(sort),
    }
}

pub fn build_niche_extra(niche: &str) -> String {
    format!("niche={}", encode_query_value(niche))
}

#[component]
pub fn Shops(list: ListQuery) -> Element {
    let controls = use_address_controls(
        &list,
        ListStart {
            view: DEFAULT_PRESET,
            extra: "",
            build_route: |list| Route::Shops { list },
        },
    );
    let mut shops =
        use_viewed_list::<ShopSummary>(SHOPS_PATH.to_string(), build_shop_view, controls);
    use_list_scroll(shops.read().is_some());
    let is_loading = matches!(shops.state()(), UseResourceState::Pending);
    rsx! {
        ExplorerHeader {
            ExportButton { path: build_export_path(SHOPS_PATH, build_shop_view, &controls), name: "shops" }
            Button { variant: ButtonVariant::Outline, onclick: move |_| shops.restart(),
                Icon { name: IconName::Refresh, class: if is_loading { "animate-spin" } else { "" } }
                "Refresh"
            }
        }
        Card { class: "overflow-hidden",
            ListToolbar { options: build_options(&PRESETS), controls, placeholder: "Search by name or domain", is_loading }
            NicheFilter { controls }
            match &*shops.read() {
                None => rsx! { LoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    EmptyState { icon: IconName::Store, title: "No shops", description: "Change the view or the search, or track a Shopify shop on the Brandtracker page." }
                },
                Some(Ok(page)) => rsx! {
                    div { class: if is_loading { "p-4 opacity-60 transition-opacity" } else { "p-4 transition-opacity" },
                        ShopGrid { key: "{page.pagination.page}", shops: page.data.clone(), on_niche: move |name: String| controls.set_extra(build_niche_extra(&name)) }
                    }
                    Pager { pagination: page.pagination.clone(), noun: "shops", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}

#[component]
fn NicheFilter(controls: ListControls) -> Element {
    let Some(niche) = find_extra_value(&(controls.extra)(), "niche") else {
        return rsx! {};
    };
    rsx! {
        div { class: "flex items-center gap-2 border-b border-border px-4 py-2 text-xs text-muted-foreground",
            "Niche:"
            button { class: "inline-flex cursor-pointer items-center gap-1 rounded-full border border-primary/50 px-2 py-0.5 text-primary hover:bg-primary/10",
                onclick: move |_| controls.set_extra(String::new()),
                "{niche}"
                Icon { name: IconName::X, class: "size-3" }
            }
        }
    }
}

#[cfg(test)]
#[path = "shops_tests.rs"]
mod tests;
