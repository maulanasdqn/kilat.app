use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::types::Product;
use crate::api::types::ProductDetail;
use crate::layout::BackLink;
use crate::route::Route;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::views::ads::build_product_ads_route;
use crate::views::bookmark_drafts::build_product_bookmark;
use crate::views::format::format_noun_count;
use crate::views::format::format_price;
use crate::views::format::format_source;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ErrorText;
use crate::views::load_state::LoadingRows;
use crate::views::product_grid::ProductImage;
use crate::views::product_words::format_ad_lead;
use crate::views::product_words::format_longest_ad;
use crate::views::product_words::format_old_price;
use crate::views::product_words::format_origin;
use crate::views::product_words::format_sales;
use crate::views::save_menu::SaveButton;
use crate::views::save_menu::SaveLook;

const ROW: &str = "flex min-h-[68px] items-center gap-4 py-3 text-foreground hover:underline";

#[component]
pub fn ProductPage(id: ReadSignal<String>) -> Element {
    let detail = use_api(move || {
        let path = format!("/products/{id}");
        async move { fetch_json::<ProductDetail>(&path).await }
    });
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-7",
            BackLink { to: Route::Products { list: ListQuery::default() }, label: "Products" }
            match &*detail.read() {
                None => rsx! { LoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! {
                    h1 { class: "text-2xl font-bold tracking-tight text-foreground", "kilat does not have this product" }
                    p { class: "text-muted-foreground", "The address can be wrong, or the product is gone. Go back to all products and search for its name." }
                },
                Some(Err(error)) => rsx! { ErrorText { error: error.clone() } },
                Some(Ok(found)) => rsx! { ProductBody { key: "{found.product.id}", detail: found.clone() } },
            }
        }
    }
}

#[component]
fn ProductBody(detail: ProductDetail) -> Element {
    let product = detail.product.clone();
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "relative h-[300px] w-full overflow-hidden rounded-lg bg-muted sm:h-[420px]", ProductImage { product: product.clone() } }
            div { class: "flex flex-col gap-1",
                h1 { class: "break-words text-2xl font-bold leading-8 tracking-tight text-foreground", "{product.title}" }
                if product.price.is_some() {
                    p { class: "text-xl font-semibold text-foreground", "{format_price(product.price, &product.currency)}" }
                }
            }
        }
        dl { class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            Fact { label: "Sold in total", text: format_sales(&detail) }
            if let Some(text) = format_old_price(&detail) {
                Fact { label: "Price", text }
            }
            Fact { label: "Where the numbers come from", text: format_origin(&product) }
        }
        div { class: "divide-y divide-border",
            ShopRow { product: product.clone(), count: detail.shop_product_count }
            AdRow { id: product.id.clone(), count: detail.ad_count, longest: detail.longest_ad_days }
            a { class: ROW, href: "{product.source_url}", target: "_blank", rel: "noopener noreferrer",
                RowText { title: format!("Open it at {}", format_source(&product.source)), text: "The page of the shop opens in a new tab" }
                Icon { name: IconName::ExternalLink, class: "size-5 shrink-0" }
            }
        }
        div { class: "sticky bottom-0 z-20 -mx-4 border-t border-border bg-background px-4 pb-4 pt-3 sm:mx-0 sm:px-0",
            SaveButton { draft: build_product_bookmark(&product), look: SaveLook::Wide }
        }
    }
}

#[component]
fn Fact(label: &'static str, text: String) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            dt { class: "text-sm font-medium text-muted-foreground", "{label}" }
            dd { class: "text-base leading-6 text-foreground", "{text}" }
        }
    }
}

#[component]
fn RowText(title: String, text: String) -> Element {
    rsx! {
        div { class: "min-w-0 flex-1",
            p { class: "truncate text-base font-semibold", "{title}" }
            p { class: "text-sm text-muted-foreground", "{text}" }
        }
    }
}

#[component]
fn ShopRow(product: Product, count: Option<i64>) -> Element {
    let name = product.shop_name.clone().unwrap_or_default();
    let (to, text) = match product.shop_id.clone() {
        Some(id) => {
            let text = count.map_or_else(
                || "See the shop and its products".to_string(),
                |total| format!("{} in this shop", format_noun_count(total, "product")),
            );
            (Route::ShopDetail { id }, text)
        }
        None if name.is_empty() => return rsx! {},
        None => {
            let list = ListQuery {
                search: name.clone(),
                ..ListQuery::default()
            };
            let text = "Search the products of this shop".to_string();
            (Route::Products { list }, text)
        }
    };
    let title = if name.is_empty() {
        "The shop".to_string()
    } else {
        name
    };
    rsx! {
        Link { to, class: ROW,
            RowText { title, text }
            Icon { name: IconName::ChevronRight, class: "size-5 shrink-0" }
        }
    }
}

#[component]
fn AdRow(id: String, count: i64, longest: Option<i64>) -> Element {
    if count == 0 {
        return rsx! {
            p { class: "py-4 text-base text-muted-foreground", "kilat has no ad that leads to this product" }
        };
    }
    rsx! {
        Link { to: build_product_ads_route(&id), class: ROW,
            RowText { title: format_ad_lead(count), text: format_longest_ad(longest, count) }
            Icon { name: IconName::ChevronRight, class: "size-5 shrink-0" }
        }
    }
}
