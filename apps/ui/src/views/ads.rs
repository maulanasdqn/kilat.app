use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::ui::card::ShowCard;
use crate::ui::empty_state::ShowEmptyState;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::pager::ShowPager;
use crate::ui::segmented::ShowSegmented;
use crate::views::ad_list::ShowAdGrid;
use crate::views::explorer_tabs::ShowExplorerHeader;
use crate::views::export_button::ShowExportButton;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::use_extra_controls;
use crate::views::paged_list::use_paged_list;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ShowListToolbar;
use crate::views::paged_list::ALL_SOURCES;
use crate::views::paged_list::SOURCE_KEY;

const ADS_PATH: &str = "/ads";
const DEFAULT_SORT: &str = "running";
const DEFAULT_MEDIA: &str = "all";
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
pub fn ShowAds() -> Element {
    let controls = use_extra_controls(ALL_SOURCES, build_ad_extra(DEFAULT_SORT, DEFAULT_MEDIA));
    let mut ads = use_paged_list::<Ad>(ADS_PATH, controls);
    let is_loading = matches!(ads.state()(), UseResourceState::Pending);
    rsx! {
        ShowExplorerHeader {
            ShowExportButton { base: ADS_PATH, filter_key: SOURCE_KEY, controls, name: "ads" }
            ShowButton { variant: ButtonVariant::Outline, onclick: move |_| ads.restart(),
                ShowIcon { name: IconName::Refresh, class: if is_loading { "animate-spin" } else { "" } }
                "Refresh"
            }
        }
        ShowCard { class: "overflow-hidden",
            ShowListToolbar { options: build_options(&SOURCE_FILTERS), controls, placeholder: "Search by brand or text", is_loading }
            ShowAdFilterBar { controls }
            match &*ads.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ShowErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    ShowEmptyState { icon: IconName::Megaphone, title: "No ads", description: "Change the filters, or collect ads on the Collect page." }
                },
                Some(Ok(page)) => rsx! {
                    div { class: if is_loading { "p-4 opacity-60 transition-opacity" } else { "p-4 transition-opacity" },
                        ShowAdGrid { key: "{page.pagination.page}", ads: page.data.clone() }
                    }
                    ShowPager { pagination: page.pagination.clone(), noun: "ads", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}

#[component]
fn ShowAdFilterBar(controls: ListControls) -> Element {
    let mut sort = use_signal(|| DEFAULT_SORT.to_string());
    let mut media = use_signal(|| DEFAULT_MEDIA.to_string());
    rsx! {
        div { class: "flex flex-wrap gap-3 border-b border-border px-4 py-3",
            ShowSegmented { options: build_options(&SORT_FILTERS), selected: sort(), on_select: move |value: String| {
                controls.set_extra(build_ad_extra(&value, &media()));
                sort.set(value);
            } }
            ShowSegmented { options: build_options(&MEDIA_FILTERS), selected: media(), on_select: move |value: String| {
                controls.set_extra(build_ad_extra(&sort(), &value));
                media.set(value);
            } }
        }
    }
}

#[cfg(test)]
#[path = "ads_tests.rs"]
mod tests;
