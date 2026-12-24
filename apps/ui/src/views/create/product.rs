use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::post_types::OwnProducts;
use crate::api::post_types::PostProduct;
use crate::api::post_types::PostRequest;
use crate::browser::wait_for_millis;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::create::own_picture::ShowOwnPicture;
use crate::views::format::format_price;

const POLL_MILLIS: u32 = 4_000;
const SHOWN_PRODUCTS: usize = 12;

pub fn use_own_products(ad_id: Option<String>) -> Signal<Option<OwnProducts>> {
    let mut own = use_signal(|| None);
    use_resource(move || {
        let query = ad_id.as_ref().map(|id| format!("?ad_id={id}"));
        let path = format!("/posts/products{}", query.unwrap_or_default());
        async move {
            loop {
                let found = fetch_json::<OwnProducts>(&path).await.unwrap_or_default();
                let is_reading = found.is_reading;
                own.set(Some(found));
                if !is_reading {
                    return;
                }
                wait_for_millis(POLL_MILLIS).await;
            }
        }
    });
    own
}

#[component]
pub fn ShowProductChoice(own: OwnProducts, draft: Signal<PostRequest>) -> Element {
    let mut is_open = use_signal(|| false);
    let picked = draft.read().product_id.clone();
    let mut rows = own.products.iter();
    let chosen = rows.find(|row| row.id == picked).or(own.products.first());
    let mut set_product = move |id: Option<String>| {
        draft.write().product_id = id;
        is_open.set(false);
    };
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            h2 { class: "text-lg font-bold leading-7 text-foreground", "Your product and its picture" }
            if own.is_reading {
                p { role: "status", class: "text-[15px] leading-6 text-muted-foreground", "kilat reads your shop now. About two minutes. Wait, or add your own picture" }
            }
            if is_open() {
                div { class: "flex flex-col gap-2",
                    for product in own.products.iter().take(SHOWN_PRODUCTS).cloned() {
                        button { key: "{product.title}{product.id:?}", r#type: "button", class: "cursor-pointer rounded-lg p-2 text-left hover:bg-background", onclick: move |_| set_product(product.id.clone()), ShowProductRow { product: product.clone() } }
                    }
                }
            } else if let Some(product) = chosen {
                div { class: "flex items-center gap-4",
                    div { class: "min-w-0 flex-1", ShowProductRow { product: product.clone(), is_own: true } }
                    if own.products.len() > 1 {
                        button { r#type: "button", class: "h-11 shrink-0 cursor-pointer px-1 text-base font-semibold text-foreground hover:underline", onclick: move |_| is_open.set(true), "Change" }
                    }
                }
            } else {
                ShowOwnPicture { draft }
            }
        }
    }
}

#[component]
fn ShowProductRow(product: PostProduct, #[props(default)] is_own: bool) -> Element {
    let price = product
        .price
        .map(|_| format_price(product.price, &product.currency));
    let suffix = if is_own { " on your shop" } else { "" };
    rsx! {
        div { class: "flex items-center gap-4",
            ShowPostPicture { image: product.image_source(), class: "size-16" }
            div { class: "min-w-0 flex-1",
                p { class: "line-clamp-2 break-words text-base font-semibold leading-6 text-foreground", "{product.title}" }
                if let Some(price) = price {
                    p { class: "text-[15px] leading-6 text-muted-foreground", "{price}{suffix}" }
                }
            }
        }
    }
}

#[component]
pub fn ShowPostPicture(image: Option<String>, class: &'static str) -> Element {
    let mut is_broken = use_signal(|| false);
    rsx! {
        div { class: "grid {class} shrink-0 place-items-center overflow-hidden rounded-lg bg-background text-muted-foreground",
            if let Some(image) = image.filter(|_| !is_broken()) {
                img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
            } else {
                ShowIcon { name: IconName::ShoppingBag, class: "size-6" }
            }
        }
    }
}
