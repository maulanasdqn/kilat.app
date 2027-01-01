use dioxus::prelude::*;

use super::carousel::use_track_ends;
use super::carousel::ShowPanelTitle;
use super::carousel::ShowRankBadge;
use super::carousel::ShowSortTabs;
use super::carousel::ShowTrack;
use super::carousel::ShowTrackArrows;
use super::carousel::TrackEnds;
use super::carousel::PANEL;
use super::products::ALL_LINK;
use crate::api::ad_types::Ad;
use crate::api::answer::ApiError;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::types::Page;
use crate::ui::icon::IconName;
use crate::views::ad_list::ShowAdCard;
use crate::views::ad_words::ad_source::find_other_runner;
use crate::views::ads::build_brand_route;
use crate::views::format::format_count;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::encode_query_value;

const SHOWN_ADS: i64 = 10;
const NEWEST: &str = "newest";
const TRACK_ID: &str = "shop-winners";
const SORTS: [(&str, &str); 2] = [("running", "Days running"), (NEWEST, "Newest")];

#[component]
pub fn ShowTopAds(name: String, total: i64) -> Element {
    let (sort, ends) = (use_signal(|| "running"), use_track_ends());
    let brand = encode_query_value(&name);
    let owner = name.clone();
    let page = use_api(move || {
        let path = format!("/ads?brand={brand}&sort={}&per_page={SHOWN_ADS}", sort());
        let choice = sort();
        async move {
            let page = fetch_json::<Page<Ad>>(&path).await?;
            Ok::<_, ApiError>((choice, page))
        }
    });
    let found = page.read().clone();
    rsx! {
        section { class: PANEL,
            div { class: "flex flex-wrap items-center gap-3",
                ShowPanelTitle { icon: IconName::Megaphone, title: "Top ads", count: format_count(total) }
                Link { to: build_brand_route(&name), class: ALL_LINK, "View all" }
                ShowTrackArrows { id: TRACK_ID, ends }
            }
            ShowSortTabs { choices: SORTS.to_vec(), chosen: sort }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(rows)) => rsx! {
                    for (choice, page) in [rows] {
                        ShowAdRow { key: "{choice}", owner: owner.clone(), page, has_places: choice != NEWEST, ends }
                    }
                },
            }
        }
    }
}

#[component]
fn ShowAdRow(owner: String, page: Page<Ad>, has_places: bool, ends: TrackEnds) -> Element {
    rsx! {
        ShowTrack { id: TRACK_ID, ends,
            for (place, ad) in page.data.into_iter().enumerate() {
                div { key: "{ad.id}", class: "relative w-72 shrink-0 snap-start",
                    if has_places {
                        ShowRankBadge { place: place + 1 }
                    }
                    ShowAdCard { reason: find_other_runner(&ad, &owner), ad }
                }
            }
        }
    }
}
