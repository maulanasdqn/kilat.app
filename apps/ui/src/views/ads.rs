use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::route::Route;
use crate::ui::button::Button;
use crate::ui::button::ButtonVariant;
use crate::ui::card::Card;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::pager::Pager;
use crate::ui::segmented::Segmented;
use crate::views::ad_list::AdGrid;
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
use crate::views::paged_list::build_source_view;
use crate::views::paged_list::use_viewed_list;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ListToolbar;
use crate::views::paged_list::ALL_SOURCES;

const ADS_PATH: &str = "/ads";
const DEFAULT_SORT: &str = "running";
const DEFAULT_MEDIA: &str = "all";
const DEFAULT_EXTRA: &str = "sort=running&media=all";
const SOURCE_FILTERS: [(&str, &str); 3] = [
    (ALL_SOURCES, "All"),
    ("meta_ads", "Meta"),
    ("google_ads", "Google"),
];
const SORT_FILTERS: [(&str, &str); 3] = [
    ("running", "Longest running"),
    ("newest", "Newest"),
    ("recent", "Last collected"),
];
const MEDIA_FILTERS: [(&str, &str); 3] =
    [("all", "All media"), ("video", "Video"), ("image", "Image")];

pub fn build_ad_extra(sort: &str, media: &str) -> String {
    format!("sort={sort}&media={media}")
}

#[component]
pub fn Ads(list: ListQuery) -> Element {
    let controls = use_address_controls(
        &list,
        ListStart {
            view: ALL_SOURCES,
            extra: DEFAULT_EXTRA,
            build_route: |list| Route::Ads { list },
        },
    );
    let mut ads = use_viewed_list::<Ad>(ADS_PATH.to_string(), build_source_view, controls);
    use_list_scroll(ads.read().is_some());
    let is_loading = matches!(ads.state()(), UseResourceState::Pending);
    rsx! {
        ExplorerHeader {
            ExportButton { path: build_export_path(ADS_PATH, build_source_view, &controls), name: "ads" }
            Button { variant: ButtonVariant::Outline, onclick: move |_| ads.restart(),
                Icon { name: IconName::Refresh, class: if is_loading { "animate-spin" } else { "" } }
                "Refresh"
            }
        }
        Card { class: "overflow-hidden",
            ListToolbar { options: build_options(&SOURCE_FILTERS), controls, placeholder: "Search by brand or text", is_loading }
            AdFilterBar { controls }
            match &*ads.read() {
                None => rsx! { LoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    EmptyState { icon: IconName::Megaphone, title: "No ads", description: "Change the filters or the search." }
                },
                Some(Ok(page)) => rsx! {
                    div { class: if is_loading { "p-4 opacity-60 transition-opacity" } else { "p-4 transition-opacity" },
                        AdGrid { key: "{page.pagination.page}", ads: page.data.clone() }
                    }
                    Pager { pagination: page.pagination.clone(), noun: "ads", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}

#[component]
fn AdFilterBar(controls: ListControls) -> Element {
    let extra = (controls.extra)();
    let sort = find_extra_value(&extra, "sort").unwrap_or_else(|| DEFAULT_SORT.to_string());
    let media = find_extra_value(&extra, "media").unwrap_or_else(|| DEFAULT_MEDIA.to_string());
    let kept_sort = sort.clone();
    let kept_media = media.clone();
    rsx! {
        div { class: "flex flex-wrap gap-3 border-b border-border px-4 py-3",
            Segmented { options: build_options(&SORT_FILTERS), selected: sort, on_select: move |value: String| controls.set_extra(build_ad_extra(&value, &kept_media)) }
            Segmented { options: build_options(&MEDIA_FILTERS), selected: media, on_select: move |value: String| controls.set_extra(build_ad_extra(&kept_sort, &value)) }
        }
    }
}

#[cfg(test)]
#[path = "ads_tests.rs"]
mod tests;
