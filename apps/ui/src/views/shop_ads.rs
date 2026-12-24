use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::ui::card::Card;
use crate::ui::card::CardHeader;
use crate::ui::pager::Pager;
use crate::views::ad_list::AdGrid;
use crate::views::list_loader::use_viewed_list;
use crate::views::load_state::ErrorText;
use crate::views::load_state::LoadingRows;
use crate::views::paged_list::build_source_view;
use crate::views::paged_list::encode_query_value;
use crate::views::paged_list::use_extra_controls;
use crate::views::paged_list::ALL_SOURCES;

const ADS_PATH: &str = "/ads";
const WWW_PREFIX: &str = "www.";

pub fn build_domain_extra(domain: &str) -> String {
    let bare = domain.strip_prefix(WWW_PREFIX).unwrap_or(domain);
    format!("domain={}&sort=running", encode_query_value(bare))
}

#[component]
pub fn ShopAds(domain: String) -> Element {
    let controls = use_extra_controls(ALL_SOURCES, build_domain_extra(&domain));
    let ads = use_viewed_list::<Ad>(ADS_PATH.to_string(), build_source_view, controls);
    rsx! {
        Card { class: "overflow-hidden",
            CardHeader {
                div {
                    h3 { class: "font-semibold", "Ads" }
                    p { class: "text-xs text-muted-foreground", "Ads that lead to this shop or run under its name, longest running first." }
                }
            }
            match &*ads.read() {
                None => rsx! { LoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ErrorText { error: error.clone() } } },
                Some(Ok(page)) => rsx! {
                    div { class: "p-4", AdGrid { ads: page.data.clone() } }
                    Pager { pagination: page.pagination.clone(), noun: "ads", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}

#[cfg(test)]
#[path = "shop_ads_tests.rs"]
mod tests;
