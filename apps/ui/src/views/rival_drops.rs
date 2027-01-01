use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::rival_types::RivalShop;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::types::Page;
use crate::api::types::Product;
use crate::route::Route;
use crate::views::product_grid::ShowProductImage;
use crate::views::product_grid::ShowTilePrice;
use crate::views::publish::SECOND;
use crate::views::rival_new::CARD;
use crate::views::rival_words::format_drop_title;

#[component]
pub fn ShowLowerPrices(shop: RivalShop) -> Element {
    let RivalShop {
        id,
        since,
        drop_count,
    } = shop;
    let path = format!("/shops/{id}/products?sort=lower&since={since}&per_page=1");
    let list = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<Page<Product>>(&path).await }
    });
    let list = list.read();
    let first = match &*list {
        Some(Ok(page)) => page.data.first().cloned(),
        _ => None,
    };
    rsx! {
        section { class: CARD,
            h2 { class: "text-xl font-bold leading-7 text-foreground", "{format_drop_title(drop_count)}" }
            if let Some(product) = first {
                ShowLowerProduct { product }
            }
            Link { to: Route::ShopPrices { id, since }, class: "flex min-h-11 items-center text-base font-semibold text-foreground underline underline-offset-4", "See the lower prices" }
        }
    }
}

#[component]
fn ShowLowerProduct(product: Product) -> Element {
    let can_write = use_session().can_write();
    let id = product.id.clone();
    let to = Route::ProductPage { id: id.clone() };
    rsx! {
        div { class: "flex items-center gap-4",
            div { class: "size-18 shrink-0 overflow-hidden rounded-lg bg-muted", ShowProductImage { product: product.clone() } }
            div { class: "min-w-0 flex-1",
                Link { to, class: "line-clamp-2 break-words text-base font-semibold leading-6 text-foreground hover:underline", "{product.title}" }
                if product.price.is_some() {
                    ShowTilePrice { product, shop_name: None }
                }
            }
        }
        if can_write {
            Link { to: Route::OwnPost { id }, class: SECOND, "Make my version" }
        }
    }
}
