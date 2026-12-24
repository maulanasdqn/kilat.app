use dioxus::prelude::*;

use crate::api::shop_types::ShopSummary;
use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::ui::card::ShowCard;
use crate::ui::empty_state::ShowEmptyState;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::pager::ShowPager;
use crate::views::explorer_tabs::ShowExplorerHeader;
use crate::views::export_button::ShowExportButton;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::encode_query_value;
use crate::views::paged_list::use_filter_controls;
use crate::views::paged_list::use_keyed_list;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ShowListToolbar;
use crate::views::paged_list::RAW_KEY;
use crate::views::shop_card::ShowShopGrid;

const SHOPS_PATH: &str = "/shops";
const DEFAULT_PRESET: &str = "sort=growth";
const PRESETS: [(&str, &str); 5] = [
    ("sort=growth", "Top scaling"),
    ("sort=launches&opened_within_days=365", "New shops"),
    ("sort=ads", "Ad leaders"),
    ("sort=products", "Most products"),
    ("sort=recent", "Last collected"),
];

pub fn build_niche_extra(niche: &str) -> String {
    format!("niche={}", encode_query_value(niche))
}

#[component]
pub fn ShowShops() -> Element {
    let controls = use_filter_controls(DEFAULT_PRESET);
    let mut shops = use_keyed_list::<ShopSummary>(SHOPS_PATH.to_string(), RAW_KEY, controls);
    let mut niche = use_signal(String::new);
    let is_loading = matches!(shops.state()(), UseResourceState::Pending);
    rsx! {
        ShowExplorerHeader {
            ShowExportButton { base: SHOPS_PATH, filter_key: RAW_KEY, controls, name: "shops" }
            ShowButton { variant: ButtonVariant::Outline, onclick: move |_| shops.restart(),
                ShowIcon { name: IconName::Refresh, class: if is_loading { "animate-spin" } else { "" } }
                "Refresh"
            }
        }
        ShowCard { class: "overflow-hidden",
            ShowListToolbar { options: build_options(&PRESETS), controls, placeholder: "Search by name or domain", is_loading }
            ShowNicheFilter { niche, controls }
            match &*shops.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ShowErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    ShowEmptyState { icon: IconName::Store, title: "No shops", description: "Change the view or the search, or track a Shopify shop on the Brandtracker page." }
                },
                Some(Ok(page)) => rsx! {
                    div { class: if is_loading { "p-4 opacity-60 transition-opacity" } else { "p-4 transition-opacity" },
                        ShowShopGrid { key: "{page.pagination.page}", shops: page.data.clone(), on_niche: move |name: String| {
                            controls.set_extra(build_niche_extra(&name));
                            niche.set(name);
                        } }
                    }
                    ShowPager { pagination: page.pagination.clone(), noun: "shops", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}

#[component]
fn ShowNicheFilter(niche: Signal<String>, controls: ListControls) -> Element {
    if niche().is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "flex items-center gap-2 border-b border-border px-4 py-2 text-xs text-muted-foreground",
            "Niche:"
            button { class: "inline-flex cursor-pointer items-center gap-1 rounded-full border border-primary/50 px-2 py-0.5 text-primary hover:bg-primary/10",
                onclick: move |_| { controls.set_extra(String::new()); niche.set(String::new()); },
                "{niche}"
                ShowIcon { name: IconName::X, class: "size-3" }
            }
        }
    }
}

#[cfg(test)]
#[path = "shops_tests.rs"]
mod tests;
