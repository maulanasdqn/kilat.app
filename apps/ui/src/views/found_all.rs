use std::future::pending;

use dioxus::prelude::*;
use serde::Deserialize;

use crate::api::ad_types::Ad;
use crate::api::client::fetch_json;
use crate::api::question_types::Question;
use crate::api::session::use_api;
use crate::api::shop_types::ShopSummary;
use crate::api::types::Product;
use crate::browser::wait_for_millis;
use crate::route::Route;
use crate::views::ad_list::ShowAdGrid;
use crate::views::brand_words::find_shop_address;
use crate::views::country_words::join_codes;
use crate::views::discover::ShowDiscoverHeader;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::ListStart;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::add_view;
use crate::views::market::use_market;
use crate::views::paged_list::encode_query_value;
use crate::views::product_grid::ShowProductGrid;
use crate::views::shop_card::ShowShopList;

const START: ListStart = ListStart {
    view: "",
    extra: "",
    build_route: |list| Route::FoundAll { list },
};
const MOST_PRODUCTS: usize = 5;
const MOST_CARDS: usize = 3;
const DELAY_MILLIS: u32 = 300;
const ALL_LINK: &str = "inline-flex h-11 shrink-0 items-center text-base font-semibold \
    text-foreground underline underline-offset-4 hover:decoration-2";
const LOOK_LINK: &str = "flex h-14 items-center justify-center rounded-lg border \
    border-foreground/40 px-4 text-base font-semibold text-foreground hover:bg-muted";

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Found {
    pub ads: Vec<Ad>,
    pub products: Vec<Product>,
    pub shops: Vec<ShopSummary>,
    pub questions: Vec<Question>,
}

impl Found {
    fn is_empty(&self) -> bool {
        self.ads.is_empty()
            && self.products.is_empty()
            && self.shops.is_empty()
            && self.questions.is_empty()
    }
}

fn build_found_path(search: &str, view: &str) -> Option<String> {
    let text = search.trim();
    if text.is_empty() {
        return None;
    }
    let text = find_shop_address(text).unwrap_or_else(|| text.to_string());
    let path = format!(
        "/search?q={}&limit={MOST_PRODUCTS}",
        encode_query_value(&text)
    );
    Some(add_view(&path, view))
}

#[component]
pub fn ShowFoundAll(list: ListQuery) -> Element {
    let controls = use_address_controls(&list, START);
    let market = use_market();
    let found = use_api(move || {
        let view = market.find_view();
        let path = view.and_then(|view| build_found_path(&(controls.search)(), &view));
        async move {
            let Some(path) = path else {
                return pending().await;
            };
            wait_for_millis(DELAY_MILLIS).await;
            fetch_json::<Found>(&path).await
        }
    });
    let search = (controls.search)().trim().to_string();
    let has_words = !search.is_empty();
    let is_loading = has_words && matches!(found.state()(), UseResourceState::Pending);
    rsx! {
        ShowDiscoverHeader { controls, placeholder: "Search ads, products and shops", is_loading }
        if !has_words {
            p { class: "text-base leading-6 text-muted-foreground", "Write a product, a brand or a shop" }
        } else {
            match &*found.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                Some(Ok(found)) => rsx! { ShowFoundParts { found: found.clone(), search } },
            }
        }
    }
}

#[component]
fn ShowFoundParts(found: Found, search: String) -> Element {
    let is_empty = found.is_empty();
    let list = ListQuery {
        search: search.clone(),
        ..ListQuery::default()
    };
    let country = join_codes(&use_market().list_chosen());
    rsx! {
        div { class: "flex flex-col gap-10",
            if is_empty {
                h2 { class: "text-lg font-bold leading-7 text-foreground [overflow-wrap:anywhere]", "kilat has nothing for {search} yet" }
            }
            if !found.ads.is_empty() {
                ShowFoundPart { title: "Ads", to: Route::Ads { list: list.clone() },
                    ShowAdGrid { ads: found.ads.into_iter().take(MOST_CARDS).collect::<Vec<_>>() }
                }
            }
            if !found.products.is_empty() {
                ShowFoundPart { title: "Products", to: Route::Products { list: list.clone() },
                    ShowProductGrid { products: found.products }
                }
            }
            if !found.shops.is_empty() {
                ShowFoundPart { title: "Shops", to: Route::Shops { list: list.clone() },
                    ShowShopList { shops: found.shops.into_iter().take(MOST_CARDS).collect::<Vec<_>>() }
                }
            }
            if !found.questions.is_empty() {
                ShowFoundPart { title: "Questions", to: Route::Questions { list },
                    ShowFoundQuestions { questions: found.questions }
                }
            }
            if !country.is_empty() {
                Link { to: Route::Looking { word: search, country }, class: LOOK_LINK, "Look for new ads with these words" }
            }
        }
    }
}

#[component]
fn ShowFoundPart(title: &'static str, to: Route, children: Element) -> Element {
    let label = format!("See all {}", title.to_lowercase());
    rsx! {
        section { class: "flex flex-col gap-4",
            div { class: "flex items-center justify-between gap-4",
                h2 { class: "text-xl font-bold leading-8 text-foreground", "{title}" }
                Link { to, class: ALL_LINK, "{label}" }
            }
            {children}
        }
    }
}

#[component]
pub fn ShowFoundQuestions(questions: Vec<Question>) -> Element {
    rsx! {
        ul { class: "flex flex-col gap-3",
            for question in questions.into_iter().take(MOST_CARDS) {
                li { key: "{question.id}", class: "relative flex flex-col gap-1 rounded-lg bg-muted p-4",
                    Link { to: Route::QuestionPlaces { id: question.id.clone() }, class: "text-base font-semibold leading-6 text-foreground outline-none [overflow-wrap:anywhere] after:absolute after:inset-0 after:rounded-lg hover:underline focus-visible:after:ring-2 focus-visible:after:ring-ring", "{question.text}" }
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{question.format_asks()}" }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "found_all_tests.rs"]
mod tests;
