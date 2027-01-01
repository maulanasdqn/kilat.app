use dioxus::prelude::*;

use crate::api::brand_types::FollowedBrand;
use crate::api::brand_types::NewsState;
use crate::api::client::fetch_json;
use crate::api::rival_types::RivalPage;
use crate::api::session::use_api;
use crate::browser::wait_for_millis;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::brand_rows::FollowState;
use crate::views::brand_rows::ShowFollowButton;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::encode_query_value;
use crate::views::rival_new::ShowNewAds;
use crate::views::rival_parts::ShowLongAds;
use crate::views::rival_parts::ShowOpenings;

const TITLE: &str = "break-words text-[1.75rem] font-bold leading-9 tracking-tight text-foreground";
#[path = "rival_drops.rs"]
mod rival_drops;
#[path = "rival_head.rs"]
mod rival_head;

use rival_drops::ShowLowerPrices;
use rival_head::ShowRivalHead;
use rival_head::ShowRivalStats;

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
        div { class: "mx-auto flex w-full max-w-[90rem] flex-col gap-6",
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

#[component]
fn ShowRivalBody(page: RivalPage, on_change: EventHandler<()>) -> Element {
    let shop = page.shop.clone();
    rsx! {
        ShowRivalHead { page: page.clone(), on_change }
        ShowRivalStats { page: page.clone() }
        div { class: "grid gap-6 xl:grid-cols-[minmax(0,2fr)_minmax(0,1fr)] xl:items-start",
            div { class: "flex min-w-0 flex-col gap-6",
                ShowNewAds { page: page.clone() }
                if page.ads.long.count > 0 {
                    ShowLongAds { page: page.clone() }
                }
            }
            div { class: "flex min-w-0 flex-col gap-6",
                if !page.ads.openings.is_empty() {
                    ShowOpenings { rows: page.ads.openings.clone() }
                }
                if let Some(shop) = shop.filter(|shop| shop.drop_count > 0) {
                    ShowLowerPrices { shop }
                }
            }
        }
    }
}
