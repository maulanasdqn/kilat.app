use dioxus::prelude::*;

use crate::api::brand_types::FollowedBrand;
use crate::api::brand_types::NewsState;
use crate::api::client::fetch_json;
use crate::api::rival_types::RivalPage;
use crate::api::session::use_api;
use crate::browser::wait_for_millis;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::ads::build_brand_route;
use crate::views::brand_rows::FollowState;
use crate::views::brand_rows::ShowFollowButton;
use crate::views::format::format_noun_count;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::encode_query_value;
use crate::views::rival_new::ShowLowerPrices;
use crate::views::rival_new::ShowNewAds;
use crate::views::rival_parts::ShowLongAds;
use crate::views::rival_parts::ShowOpenings;
use crate::views::rival_words::format_rival_look;
use crate::views::shop_place::WIDE_LINK;

const TITLE: &str = "break-words text-[1.75rem] font-bold leading-9 tracking-tight text-foreground";
const LINE: &str = "text-base leading-6 text-muted-foreground";
const LOOK_MILLIS: u32 = 10_000;

#[component]
pub fn ShowRival(name: ReadSignal<Vec<String>>) -> Element {
    let mut page = use_api(move || {
        let name = encode_query_value(&name().join("/"));
        async move { fetch_json::<RivalPage>(&format!("/brands/page?brand={name}")).await }
    });
    use_effect(move || {
        let is_looking =
            matches!(&*page.read(), Some(Ok(page)) if page.look.state == NewsState::Looking);
        if is_looking {
            spawn(async move {
                wait_for_millis(LOOK_MILLIS).await;
                page.restart();
            });
        }
    });
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-8",
            ShowBackLink { to: Route::Brands { list: ListQuery::default() }, label: "Brands" }
            match &*page.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! {
                    ShowNewRival { brand: name().join("/"), on_change: move |()| page.restart() }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                Some(Ok(found)) => rsx! { ShowRivalBody { page: found.clone(), on_change: move |()| page.restart() } },
            }
        }
    }
}

#[component]
fn ShowNewRival(brand: String, on_change: EventHandler<()>) -> Element {
    let row = FollowedBrand {
        brand: brand.clone(),
        shop_id: None,
        landing_domain: None,
        ad_count: 0,
        longest_days: None,
        launch_count: None,
    };
    rsx! {
        div { class: "flex flex-col items-start gap-4",
            div {
                h1 { class: TITLE, "{brand}" }
                p { class: LINE, "kilat has no ad of this brand yet. Follow it, and kilat looks for its ads each night." }
            }
            ShowFollowButton { row, state: FollowState::Open, on_change }
        }
    }
}

fn build_follow_row(page: &RivalPage) -> FollowedBrand {
    FollowedBrand {
        brand: page.brand.clone(),
        shop_id: page.shop.as_ref().map(|shop| shop.id.clone()),
        landing_domain: page.landing_domain.clone(),
        ad_count: page.total,
        longest_days: None,
        launch_count: None,
    }
}

#[component]
fn ShowRivalBody(page: RivalPage, on_change: EventHandler<()>) -> Element {
    let shop = page.shop.clone();
    rsx! {
        ShowRivalHead { page: page.clone(), on_change }
        ShowNewAds { page: page.clone() }
        if let Some(shop) = shop.clone().filter(|shop| shop.drop_count > 0) {
            ShowLowerPrices { shop }
        }
        if page.ads.long.count > 0 {
            ShowLongAds { page: page.clone() }
        }
        if !page.ads.openings.is_empty() {
            ShowOpenings { rows: page.ads.openings.clone() }
        }
        div { class: "flex flex-col gap-3",
            if page.total > 0 {
                Link { to: build_brand_route(&page.brand), class: WIDE_LINK, "See all {format_noun_count(page.total, \"ad\")}" }
            }
            if let Some(shop) = shop {
                Link { to: Route::ShopDetail { id: shop.id }, class: WIDE_LINK, "See what they sell" }
            }
        }
    }
}

#[component]
fn ShowRivalHead(page: RivalPage, on_change: EventHandler<()>) -> Element {
    let state = if page.is_followed {
        FollowState::Following
    } else {
        FollowState::Open
    };
    let look = format_rival_look(&page.look);
    let tone = if page.look.state == NewsState::Failed {
        "text-warning"
    } else {
        "text-muted-foreground"
    };
    rsx! {
        div { class: "flex flex-wrap items-start justify-between gap-4",
            div { class: "min-w-0 flex-1 basis-48",
                h1 { class: "break-words {TITLE}", "{page.brand}" }
                if let Some(domain) = &page.landing_domain {
                    p { class: "break-words {LINE}", "{domain}" }
                }
                if !look.is_empty() {
                    p { role: "status", class: "text-base leading-6 {tone}", "{look}" }
                }
            }
            ShowFollowButton { key: "{page.is_followed}", row: build_follow_row(&page), state, on_change }
        }
    }
}
