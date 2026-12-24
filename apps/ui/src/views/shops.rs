use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shop_types::ShopSummary;
use crate::route::Route;
use crate::ui::empty_state::ShowEmptyState;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::pager::ShowPager;
use crate::views::discover::ShowDiscoverHeader;
use crate::views::export_button::build_export_path;
use crate::views::export_button::ShowExportButton;
use crate::views::filter_sheet::build_choices;
use crate::views::filter_sheet::use_match_label;
use crate::views::filter_sheet::ShowChoiceRow;
use crate::views::filter_sheet::ShowFilterButton;
use crate::views::filter_sheet::ShowFilterSheet;
use crate::views::filter_sheet::ShowSortList;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::use_list_scroll;
use crate::views::list_address::ListStart;
use crate::views::list_loader::use_viewed_list;
use crate::views::list_query::find_extra_value;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::build_sort_view;
use crate::views::paged_list::encode_query_value;
use crate::views::paged_list::ListControls;
use crate::views::shop_card::ShowShopGrid;

const SHOPS_PATH: &str = "/shops";
const NEW_SHOPS: &str = "new";
const DEFAULT_PRESET: &str = "growth";
const PRESETS: [(&str, &str); 5] = [
    ("growth", "Growing fastest"),
    (NEW_SHOPS, "New shops"),
    ("ads", "Most ads"),
    ("products", "Most products"),
    ("recent", "Last checked"),
];

fn find_preset_title(view: &str) -> &'static str {
    let found = PRESETS.iter().find(|(value, _)| *value == view);
    found.map_or(PRESETS[0].1, |(_, label)| label)
}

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
pub fn ShowShops(list: ListQuery) -> Element {
    let controls = use_address_controls(
        &list,
        ListStart {
            view: DEFAULT_PRESET,
            extra: "",
            build_route: |list| Route::Shops { list },
        },
    );
    let shops = use_viewed_list::<ShopSummary>(SHOPS_PATH.to_string(), build_shop_view, controls);
    use_list_scroll(shops.read().is_some());
    let mut is_filter_open = use_signal(|| false);
    let title = find_preset_title(&(controls.source)());
    let is_loading = matches!(shops.state()(), UseResourceState::Pending);
    rsx! {
        ShowDiscoverHeader { controls, placeholder: "Search by name or domain", is_loading,
            ShowFilterButton { onclick: move |()| is_filter_open.set(true) }
        }
        if is_filter_open() {
            ShowShopFilterSheet { controls, on_close: move |()| is_filter_open.set(false) }
        }
        div { class: "flex min-h-11 items-center justify-between gap-4",
            h2 { class: "text-xl font-bold text-foreground", "{title}" }
            div { class: "hidden lg:block", ShowExportButton { path: build_export_path(SHOPS_PATH, build_shop_view, &controls), name: "shops" } }
        }
        ShowNicheFilter { controls }
        div {
            match &*shops.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    ShowEmptyState { icon: IconName::Store, title: "No shops", description: "Change the filter or the search, or follow a Shopify shop in Competitors." }
                },
                Some(Ok(page)) => rsx! {
                    div { class: if is_loading { "opacity-60 transition-opacity" } else { "transition-opacity" },
                        ShowShopGrid { key: "{page.pagination.page}", shops: page.data.clone(), on_niche: move |name: String| controls.set_extra(build_niche_extra(&name)) }
                    }
                    ShowPager { pagination: page.pagination.clone(), noun: "shops", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}

#[component]
fn ShowShopFilterSheet(controls: ListControls, on_close: EventHandler<()>) -> Element {
    let mut view = use_signal(|| (controls.source)());
    let mut extra = use_signal(|| (controls.extra)());
    let path = use_memo(move || {
        let text = encode_query_value((controls.search)().trim());
        let sort = build_shop_view(&view());
        format!("{SHOPS_PATH}?per_page=1&q={text}&{sort}&{extra}")
    });
    let label = use_match_label("shop", path.into());
    let niches = use_api(|| async move { fetch_json::<Vec<String>>("/niches").await });
    let names = niches
        .read()
        .clone()
        .and_then(Result::ok)
        .unwrap_or_default();
    let selected = find_extra_value(&extra(), "niche").unwrap_or_default();
    let options = std::iter::once((String::new(), "All".to_string()))
        .chain(names.into_iter().map(|name| (name.clone(), name)))
        .collect::<Vec<_>>();
    let save = move |()| {
        controls.set_view(view());
        controls.set_extra(extra());
        on_close.call(());
    };
    let clear = move |()| {
        view.set(DEFAULT_PRESET.to_string());
        extra.set(String::new());
    };
    rsx! {
        ShowFilterSheet { title: "Filter the shops", label, on_save: save, on_clear: clear, on_close,
            ShowChoiceRow { title: "What the shop sells", options, selected, on_pick: move |name: String| extra.set(if name.is_empty() { name } else { build_niche_extra(&name) }) }
            ShowSortList { options: build_choices(&PRESETS), selected: view(), on_pick: move |sort| view.set(sort) }
        }
    }
}

#[component]
fn ShowNicheFilter(controls: ListControls) -> Element {
    let Some(niche) = find_extra_value(&(controls.extra)(), "niche") else {
        return rsx! {};
    };
    rsx! {
        div { class: "flex items-center gap-2 text-sm text-muted-foreground",
            "Niche:"
            button { class: "inline-flex h-11 cursor-pointer items-center gap-1 rounded-full bg-muted px-4 text-[15px] font-semibold text-foreground hover:bg-muted/70",
                onclick: move |_| controls.set_extra(String::new()),
                "{niche}"
                ShowIcon { name: IconName::X, class: "size-3" }
            }
        }
    }
}

#[cfg(test)]
#[path = "shops_tests.rs"]
mod tests;
