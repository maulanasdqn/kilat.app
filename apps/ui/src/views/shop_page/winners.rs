use dioxus::prelude::*;

use super::carousel::ShowPanelTitle;
use super::carousel::ShowRankBadge;
use super::carousel::ShowSortTabs;
use super::carousel::ShowTrackArrows;
use super::carousel::PANEL;
use super::carousel::TRACK;
use super::products::ALL_LINK;
use crate::api::ad_types::Ad;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::types::Page;
use crate::ui::icon::IconName;
use crate::views::ad_list::ShowAdCard;
use crate::views::ads::build_brand_route;
use crate::views::format::format_count;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::encode_query_value;

const SHOWN_ADS: i64 = 10;
const TRACK_ID: &str = "shop-winners";
const SORTS: [(&str, &str); 2] = [("running", "Days running"), ("newest", "Newest")];

#[component]
pub fn ShowTopAds(name: String, total: i64) -> Element {
    let sort = use_signal(|| "running");
    let brand = encode_query_value(&name);
    let page = use_api(move || {
        let path = format!("/ads?brand={brand}&sort={}&per_page={SHOWN_ADS}", sort());
        async move { fetch_json::<Page<Ad>>(&path).await }
    });
    let found = page.read().clone();
    rsx! {
        section { class: PANEL,
            div { class: "flex flex-wrap items-center gap-3",
                ShowPanelTitle { icon: IconName::Megaphone, title: "Top ads", count: format_count(total) }
                Link { to: build_brand_route(&name), class: ALL_LINK, "View all" }
                ShowTrackArrows { id: TRACK_ID }
            }
            ShowSortTabs { choices: SORTS.to_vec(), chosen: sort }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(page)) => rsx! {
                    div { id: TRACK_ID, class: TRACK,
                        for (place, ad) in page.data.into_iter().enumerate() {
                            div { key: "{ad.id}", class: "relative w-72 shrink-0 snap-start",
                                ShowRankBadge { place: place + 1 }
                                ShowAdCard { ad }
                            }
                        }
                    }
                },
            }
        }
    }
}
