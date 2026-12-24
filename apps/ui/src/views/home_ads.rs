use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::brand_types::BrandNews;
use crate::api::brand_types::FittingAd;
use crate::api::brand_types::FittingPage;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_list::ShowAdCard;
use crate::views::ad_list::ShowAdGrid;
use crate::views::ad_words::find_ad_image;
use crate::views::ad_words::format_ad_title;
use crate::views::ads::build_new_ads_route;
use crate::views::format::format_noun_count;
use crate::views::home_parts::ShowHomeSection;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::use_market;
use crate::views::market_list::use_market_page;
use crate::views::setup::format_reason;

const HOME_ADS: usize = 3;

#[component]
pub fn ShowBrandNews() -> Element {
    let news = use_api(|| fetch_json::<Vec<BrandNews>>("/brand/news"));
    let Some(Ok(rows)) = news.read().clone() else {
        return rsx! {};
    };
    if rows.is_empty() {
        return rsx! {};
    }
    rsx! {
        ShowHomeSection { title: "New from your competitors", to: Route::Brands { list: ListQuery::default() }, link_label: "All brands",
            div { class: "flex flex-col gap-3",
                for row in rows {
                    ShowNewsRow { key: "{row.brand}", row }
                }
            }
        }
    }
}

#[component]
fn ShowNewsRow(row: BrandNews) -> Element {
    let to = if row.ad_count == 1 {
        Route::AdPage {
            id: row.ad.id.clone(),
        }
    } else {
        build_new_ads_route(&row.brand)
    };
    let place = use_market().find_far_place(&row.ad);
    let title = format!(
        "{} started {} this week",
        row.brand,
        format_noun_count(row.ad_count, "ad")
    );
    rsx! {
        Link { to, class: "group flex items-center gap-4 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring",
            div { class: "grid size-[72px] shrink-0 place-items-center overflow-hidden rounded-lg bg-muted text-muted-foreground",
                if let Some(image) = find_ad_image(&row.ad) {
                    img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer" }
                } else {
                    ShowIcon { name: IconName::Megaphone, class: "size-6" }
                }
            }
            div { class: "min-w-0",
                p { class: "text-base font-semibold text-foreground group-hover:underline", "{title}" }
                p { class: "line-clamp-2 text-[15px] leading-6 text-muted-foreground", "{format_ad_title(&row.ad)}" }
                if let Some(place) = place {
                    p { class: "text-sm leading-5 text-muted-foreground", "{place}" }
                }
            }
        }
    }
}

#[component]
pub fn ShowHomeAds() -> Element {
    let page = use_api(|| async {
        fetch_json::<FittingPage>(&format!("/brand/ads?limit={HOME_ADS}")).await
    });
    let found = page.read().clone();
    match found {
        None => rsx! { ShowLoadingRows {} },
        Some(Err(error)) => rsx! { ShowErrorText { error } },
        Some(Ok(page)) if page.items.is_empty() => rsx! { ShowMarketAds {} },
        Some(Ok(page)) => rsx! {
            ShowHomeSection { title: "Ads for your brand", to: Route::Ads { list: ListQuery::default() }, link_label: "All ads",
                ShowFittingGrid { ads: page.items }
            }
        },
    }
}

#[component]
pub fn ShowFittingGrid(ads: Vec<FittingAd>) -> Element {
    rsx! {
        div { class: "motion-stagger grid grid-cols-1 gap-x-5 gap-y-9 sm:grid-cols-2 xl:grid-cols-3",
            for row in ads {
                ShowAdCard { key: "{row.ad.id}", reason: format_reason(&row.reason), ad: row.ad }
            }
        }
    }
}

#[component]
fn ShowMarketAds() -> Element {
    let page = use_market_page::<Ad>(|| format!("/ads?sort=running&per_page={HOME_ADS}"));
    let Some(Ok(page)) = page.read().clone() else {
        return rsx! {};
    };
    if page.data.is_empty() {
        return rsx! {};
    }
    rsx! {
        ShowHomeSection { title: "Longest running ads", to: Route::Ads { list: ListQuery::default() }, link_label: "All ads",
            ShowAdGrid { ads: page.data }
        }
    }
}
