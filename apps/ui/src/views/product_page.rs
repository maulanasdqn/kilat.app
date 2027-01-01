use dioxus::prelude::*;

use crate::api::early::use_page_api;
use crate::api::session::use_session;
use crate::api::types::Product;
use crate::api::types::ProductDetail;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::MAIN_PART;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ads::build_product_ads_route;
use crate::views::bookmark_drafts::build_product_bookmark;
use crate::views::format::format_noun_count;
use crate::views::format::format_price;
use crate::views::format::format_source;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::place_words::format_recent_places;
use crate::views::product_grid::ShowProductImage;
use crate::views::product_words::format_ad_lead;
use crate::views::product_words::format_longest_ad;
use crate::views::product_words::format_old_price;
use crate::views::product_words::format_origin;
use crate::views::product_words::format_sales;
use crate::views::save_menu::SaveLook;
use crate::views::save_menu::ShowSaveButton;

#[path = "product_version_row.rs"]
mod product_version_row;

use product_version_row::ShowVersionRow;

const ACTIONS: &str = "order-last flex-row gap-3 lg:static lg:order-none lg:border-0 lg:p-0";
const ROW: &str = "flex min-h-17 items-center gap-4 py-3 text-foreground hover:underline";

#[component]
pub fn ShowProductPage(id: ReadSignal<String>) -> Element {
    let detail = use_page_api::<ProductDetail>(move || format!("/products/{id}"));
    rsx! {
        div { class: "mx-auto flex w-full max-w-6xl flex-col gap-6",
            ShowBackLink { to: Route::Products { list: ListQuery::default() }, label: "Products" }
            match &*detail.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! {
                    h1 { class: "text-2xl font-bold tracking-tight text-foreground", "kilat does not have this product" }
                    p { class: "text-muted-foreground", "The address can be wrong, or the product is gone. Go back to all products and search for its name." }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                Some(Ok(found)) => rsx! { ShowProductBody { key: "{found.product.id}", detail: found.clone() } },
            }
        }
    }
}

#[component]
fn ShowProductBody(detail: ProductDetail) -> Element {
    let product = detail.product.clone();
    rsx! {
        div { class: "grid gap-8 lg:grid-cols-[minmax(0,5fr)_minmax(0,6fr)] lg:items-start",
            div { class: "motion-fade aspect-square w-full overflow-hidden rounded-2xl border border-border bg-muted lg:sticky lg:top-6", ShowProductImage { product: product.clone() } }
            div { class: "flex min-w-0 flex-col gap-6",
                ShowProductHead { product: product.clone() }
                ShowProductActions { product: product.clone() }
                ShowVersionRow { product: product.clone(), others: detail.other_colors.clone() }
                dl { class: "motion-stagger grid gap-3 sm:grid-cols-2",
                    if let Some(recent) = &detail.recent_places {
                        ShowFact { label: "Best sellers of this shop, last 30 days", text: format_recent_places(recent) }
                    }
                    ShowFact { label: "Sold in total", text: format_sales(&detail) }
                    if let Some(text) = format_old_price(&detail) {
                        ShowFact { label: "Price", text }
                    }
                    ShowFact { label: "Where the numbers come from", text: format_origin(&product) }
                }
                div { class: "divide-y divide-border rounded-2xl border border-border bg-card px-5",
                    ShowShopRow { product: product.clone(), count: detail.shop_product_count }
                    ShowAdRow { id: product.id.clone(), count: detail.ad_count, longest: detail.longest_ad_days }
                    a { class: ROW, href: "{product.source_url}", target: "_blank", rel: "noopener noreferrer",
                        ShowRowText { title: format!("Open it at {}", format_source(&product.source)), text: "The page of the shop opens in a new tab" }
                        ShowIcon { name: IconName::ExternalLink, class: "size-5 shrink-0" }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowProductHead(product: Product) -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "flex flex-col gap-2",
                if let Some(shop) = product.shop_name.clone().filter(|name| !name.is_empty()) {
                    p { class: "w-fit rounded-full bg-muted px-3 py-1 text-sm font-semibold text-muted-foreground", "{shop}" }
                }
                h1 { class: "break-words text-[1.75rem] font-bold leading-9 tracking-tight text-foreground", "{product.title}" }
                if product.price.is_some() {
                    p { class: "whitespace-nowrap text-2xl font-semibold tabular-nums text-foreground", "{format_price(product.price, &product.currency)}" }
                }
            }
        }
    }
}

#[component]
fn ShowProductActions(product: Product) -> Element {
    let can_write = use_session().can_write();
    let save_width = if can_write {
        "w-32 shrink-0"
    } else {
        "w-full sm:w-80"
    };
    rsx! {
        ShowActionBar { class: ACTIONS,
            div { class: "{MAIN_PART} w-full short:order-last short:w-auto",
                div { class: "flex gap-3",
                    if can_write {
                        Link { to: Route::OwnPost { id: product.id.clone() }, class: "flex h-12 min-w-0 flex-1 items-center justify-center rounded-lg bg-primary px-3 text-base font-semibold text-primary-foreground hover:bg-primary/85", "Make a post for my own" }
                    }
                    div { class: save_width, ShowSaveButton { draft: build_product_bookmark(&product), look: SaveLook::Wide } }
                }
            }
        }
    }
}

#[component]
fn ShowFact(label: &'static str, text: String) -> Element {
    rsx! {
        div { class: "motion-lift flex flex-col gap-1 rounded-xl border border-border bg-card p-4",
            dt { class: "text-sm font-medium text-muted-foreground", "{label}" }
            dd { class: "text-base font-semibold leading-6 text-foreground", "{text}" }
        }
    }
}

#[component]
fn ShowRowText(title: String, text: String) -> Element {
    rsx! {
        div { class: "min-w-0 flex-1",
            p { class: "truncate text-base font-semibold", "{title}" }
            p { class: "text-sm text-muted-foreground", "{text}" }
        }
    }
}

#[component]
fn ShowShopRow(product: Product, count: Option<i64>) -> Element {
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
            ShowRowText { title, text }
            ShowIcon { name: IconName::ChevronRight, class: "size-5 shrink-0" }
        }
    }
}

#[component]
fn ShowAdRow(id: String, count: i64, longest: Option<i64>) -> Element {
    if count == 0 {
        return rsx! {
            p { class: "py-4 text-base text-muted-foreground", "kilat has no ad that leads to this product" }
        };
    }
    rsx! {
        Link { to: build_product_ads_route(&id), class: ROW,
            ShowRowText { title: format_ad_lead(count), text: format_longest_ad(longest, count) }
            ShowIcon { name: IconName::ChevronRight, class: "size-5 shrink-0" }
        }
    }
}
