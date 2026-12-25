use dioxus::prelude::*;

use crate::api::media::build_small_source;
use crate::api::shop_types::ProductCard;
use crate::api::shop_types::ShopSummary;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::market::use_market;
use crate::views::shop_track::ShowTrackButton;
use crate::views::shop_words::format_shop_news;
use crate::views::shop_words::format_shop_place;

const SHOWN_PICTURES: usize = 3;
const FACT: &str = "text-[0.9375rem] leading-6";

#[component]
pub fn ShowShopList(shops: Vec<ShopSummary>) -> Element {
    rsx! {
        div { class: "motion-stagger grid grid-cols-1 gap-x-8 gap-y-8 md:grid-cols-2 xl:grid-cols-3",
            for shop in shops {
                ShowShopCard { key: "{shop.id}", shop }
            }
        }
    }
}

#[component]
fn ShowShopCard(shop: ShopSummary) -> Element {
    let known = (use_market().known)();
    let to = Route::ShopDetail {
        id: shop.id.clone(),
    };
    rsx! {
        div { class: "group relative flex flex-col gap-3 rounded-lg focus-within:ring-2 focus-within:ring-ring",
            div { class: "flex items-center gap-3",
                div { class: "min-w-0 flex-1",
                    Link { to, class: "line-clamp-2 break-words text-lg font-bold leading-6 text-foreground outline-none after:absolute after:inset-0 after:rounded-lg group-hover:underline", "{shop.name}" }
                    if let Some(news) = format_shop_news(&shop) {
                        p { class: "{FACT} text-foreground", "{news}" }
                    }
                    if let Some(place) = format_shop_place(&shop, &known) {
                        p { class: "{FACT} text-muted-foreground", "{place}" }
                    }
                }
                div { class: "relative z-10 shrink-0", ShowTrackButton { id: shop.id.clone(), name: shop.name.clone(), is_tracked: shop.is_tracked } }
            }
            ShowProductStrip { products: shop.top_products }
        }
    }
}

#[component]
fn ShowProductStrip(products: Vec<ProductCard>) -> Element {
    if products.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "grid grid-cols-3 gap-2",
            for product in products.into_iter().take(SHOWN_PICTURES) {
                ShowProductThumb { key: "{product.id}", product }
            }
        }
    }
}

#[component]
pub fn ShowProductThumb(product: ProductCard) -> Element {
    let mut is_broken = use_signal(|| false);
    rsx! {
        div { class: "aspect-[7/6] w-full overflow-hidden rounded-lg bg-muted",
            if let Some(url) = product.image_source().filter(|_| !is_broken()).map(build_small_source) {
                img { class: "size-full object-cover", src: "{url}", alt: "{product.title}", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
            } else {
                div { class: "grid size-full place-items-center text-muted-foreground", ShowIcon { name: IconName::ShoppingBag, class: "size-6" } }
            }
        }
    }
}
