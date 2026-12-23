use dioxus::prelude::*;

use crate::api::types::Ad;
use crate::ui::button::Button;
use crate::ui::button::ButtonVariant;
use crate::ui::card::Card;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::pager::Pager;
use crate::views::ad_list::AdGrid;
use crate::views::load_state::ErrorText;
use crate::views::load_state::LoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::use_list_controls;
use crate::views::paged_list::use_paged_list;
use crate::views::paged_list::ListToolbar;
use crate::views::paged_list::ALL_SOURCES;

const ADS_PATH: &str = "/ads";
const SOURCE_FILTERS: [(&str, &str); 3] = [
    (ALL_SOURCES, "All"),
    ("meta_ads", "Meta"),
    ("google_ads", "Google"),
];

#[component]
pub fn Ads() -> Element {
    let controls = use_list_controls();
    let mut ads = use_paged_list::<Ad>(ADS_PATH, controls);
    let is_loading = matches!(ads.state()(), UseResourceState::Pending);
    rsx! {
        PageHeader { title: "Ads", description: "Active ads from the Meta Ad Library and Google Ads Transparency.",
            Button { variant: ButtonVariant::Outline, onclick: move |_| ads.restart(),
                Icon { name: IconName::Refresh, class: if is_loading { "animate-spin" } else { "" } }
                "Refresh"
            }
        }
        Card { class: "overflow-hidden",
            ListToolbar { options: build_options(&SOURCE_FILTERS), controls, placeholder: "Search by brand or text", is_loading }
            match &*ads.read() {
                None => rsx! { LoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    EmptyState { icon: IconName::Megaphone, title: "No ads", description: "Change the search, or collect ads on the Collect page." }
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
