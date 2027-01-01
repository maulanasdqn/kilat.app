use dioxus::prelude::*;

use super::carousel::use_track_ends;
use super::carousel::ShowPanelTitle;
use super::carousel::ShowRankBadge;
use super::carousel::ShowSortTabs;
use super::carousel::ShowTrack;
use super::carousel::ShowTrackArrows;
use super::carousel::TrackEnds;
use super::carousel::PANEL;
use crate::api::answer::ApiError;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::types::Page;
use crate::api::types::Product;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::views::bookmark_drafts::build_product_bookmark;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::product_grid::ShowProductImage;
use crate::views::product_words::format_row_price;
use crate::views::product_words::format_versions;
use crate::views::save_menu::SaveLook;
use crate::views::save_menu::ShowSaveButton;

const RANK: &str = "rank";
const SHOWN_PRODUCTS: i64 = 12;
const TRACK_ID: &str = "shop-products";
pub const ALL_LINK: &str = "inline-flex h-7 shrink-0 items-center rounded-full bg-primary px-3 \
    text-[0.9375rem] font-semibold text-primary-foreground hover:bg-primary/85";
const SORTS: [(&str, &str); 3] = [
    (RANK, "Best seller rank"),
    ("newest", "Newest"),
    ("price_high", "Highest price"),
];

fn find_shown_rank(product: &Product, has_ranks: bool) -> Option<usize> {
    let rank = product.sales_rank.filter(|_| has_ranks)?;
    usize::try_from(rank).ok()
}

#[component]
pub fn ShowProductTrack(id: String) -> Element {
    let (sort, ends) = (use_signal(|| RANK), use_track_ends());
    let path_id = id.clone();
    let page = use_api(move || {
        let path = format!(
            "/shops/{path_id}/products?sort={}&per_page={SHOWN_PRODUCTS}",
            sort()
        );
        let choice = sort();
        async move {
            let page = fetch_json::<Page<Product>>(&path).await?;
            Ok::<_, ApiError>((choice, page))
        }
    });
    let found = page.read().clone();
    rsx! {
        section { class: PANEL,
            div { class: "flex flex-wrap items-center gap-3",
                ShowPanelTitle { icon: IconName::ShoppingBag, title: "Products" }
                Link { to: Route::ShopProducts { id }, class: ALL_LINK, "View all" }
                ShowTrackArrows { id: TRACK_ID, ends }
            }
            ShowSortTabs { choices: SORTS.to_vec(), chosen: sort }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(rows)) => rsx! {
                    for (choice, page) in [rows] {
                        ShowProductRow { key: "{choice}", page, has_ranks: choice == RANK, ends }
                    }
                },
            }
        }
    }
}

#[component]
fn ShowProductRow(page: Page<Product>, has_ranks: bool, ends: TrackEnds) -> Element {
    if page.data.is_empty() {
        return rsx! {
            p { class: "py-8 text-center text-[0.9375rem] text-muted-foreground", "kilat has no product of this shop yet" }
        };
    }
    rsx! {
        ShowTrack { id: TRACK_ID, ends,
            for product in page.data {
                ShowProductTile { key: "{product.id}", place: find_shown_rank(&product, has_ranks), product }
            }
        }
    }
}

#[component]
fn ShowProductTile(place: Option<usize>, product: Product) -> Element {
    let to = Route::ProductPage {
        id: product.id.clone(),
    };
    rsx! {
        div { class: "relative w-52 shrink-0 snap-start",
            if let Some(place) = place { ShowRankBadge { place } }
            div { class: "flex h-full flex-col overflow-hidden rounded-xl border border-border bg-background/40",
                Link { to, class: "group flex flex-1 flex-col outline-none focus-visible:ring-2 focus-visible:ring-ring",
                    div { class: "aspect-square w-full overflow-hidden bg-muted", ShowProductImage { product: product.clone() } }
                    div { class: "flex flex-col gap-0.5 px-3 pt-2.5",
                        p { class: "line-clamp-2 text-[0.9375rem] font-medium leading-6 text-foreground group-hover:underline", "{product.title}" }
                        if product.price.is_some() {
                            p { class: "text-[0.9375rem] tabular-nums text-muted-foreground", "{format_row_price(&product)}" }
                        }
                        if let Some(versions) = format_versions(&product) {
                            p { class: "text-[0.9375rem] text-muted-foreground", "{versions}" }
                        }
                    }
                }
                div { class: "flex justify-end px-2 pb-2", ShowSaveButton { draft: build_product_bookmark(&product), look: SaveLook::Icon } }
            }
        }
    }
}
