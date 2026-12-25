use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::media::build_small_source;
use crate::api::own_types::OwnProducts;
use crate::api::post_types::PostProduct;
use crate::api::post_types::PostRequest;
use crate::browser::wait_for_millis;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::create::request::has_own_product;
use crate::views::create::subject::ShowBrandSubject;
use crate::views::format::format_price;
use crate::views::paged_list::encode_query_value;

const POLL_MILLIS: u32 = 4_000;
const TYPE_MILLIS: u32 = 500;

fn build_products_path(ad_id: Option<&String>, idea: &str) -> String {
    let text = encode_query_value(idea);
    match ad_id {
        Some(id) => format!("/posts/products?ad_id={id}&text={text}"),
        None => format!("/posts/products?text={text}"),
    }
}

pub fn use_own_products(
    ad_id: Option<String>,
    draft: Signal<PostRequest>,
) -> Signal<Option<OwnProducts>> {
    let mut own = use_signal(|| None);
    let idea = use_memo(move || {
        let draft = draft.read();
        let idea = draft.idea.clone().unwrap_or_default();
        idea.trim().to_string()
    });
    use_resource(move || {
        let path = build_products_path(ad_id.as_ref(), &idea());
        let is_first = own.peek().is_none();
        async move {
            if !is_first {
                wait_for_millis(TYPE_MILLIS).await;
            }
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
pub fn ShowProductChoice(
    own: OwnProducts,
    draft: Signal<PostRequest>,
    #[props(default)] is_plain: bool,
    #[props(default = true)] has_picture: bool,
) -> Element {
    let mut is_open = use_signal(|| false);
    let picked = draft.read().product_id.clone();
    let mut rows = own.products.iter();
    let chosen = rows.find(|row| row.id == picked).or(own.products.first());
    let set_product = move |id: Option<String>| {
        draft.write().product_id = id;
        is_open.set(false);
    };
    let is_waiting = own.is_reading && !has_own_product(&draft.read());
    if chosen.is_none() && !is_waiting {
        return rsx! {
            ShowBrandSubject { subject: own.subject.clone(), draft, has_picture }
        };
    }
    let is_line = is_plain && !is_open() && chosen.is_some();
    let look = if is_line {
        ""
    } else {
        "rounded-lg bg-muted p-5"
    };
    rsx! {
        section { class: "flex flex-col gap-4 {look}", aria_label: "Your product",
            if !is_line {
                h2 { class: "text-lg font-bold leading-7 text-foreground", "Your product and its picture" }
            }
            if is_waiting {
                p { role: "status", class: "text-[0.9375rem] leading-6 text-muted-foreground", "kilat reads your products, then it writes your post" }
            }
            if is_open() {
                ShowProductList { products: own.products.clone(), on_choice: set_product }
            } else if let Some(product) = chosen {
                ShowChosenRow { product: product.clone(), is_plain, has_choice: own.products.len() > 1, on_open: move |()| is_open.set(true) }
            }
        }
    }
}

#[component]
fn ShowChosenRow(
    product: PostProduct,
    is_plain: bool,
    has_choice: bool,
    on_open: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center gap-x-4",
            div { class: "min-w-36 flex-1", ShowProductRow { product, is_own: true, is_plain } }
            if has_choice {
                button { r#type: "button", class: "h-11 shrink-0 cursor-pointer px-1 text-base font-semibold text-foreground hover:underline", aria_label: "Change the product", onclick: move |_| on_open.call(()), "Change" }
            }
        }
    }
}

#[component]
fn ShowProductList(products: Vec<PostProduct>, on_choice: EventHandler<Option<String>>) -> Element {
    rsx! {
        div { class: "flex max-h-[60dvh] flex-col gap-2 overflow-y-auto",
            for product in products {
                button { key: "{product.title}{product.id:?}", r#type: "button", class: "cursor-pointer rounded-lg p-2 text-left hover:bg-background", onclick: move |_| on_choice.call(product.id.clone()), ShowProductRow { product: product.clone() } }
            }
        }
    }
}

#[component]
fn ShowProductRow(
    product: PostProduct,
    #[props(default)] is_own: bool,
    #[props(default)] is_plain: bool,
) -> Element {
    let price = product
        .price
        .map(|_| format_price(product.price, &product.currency));
    let suffix = if is_own && !is_plain {
        " on your shop"
    } else {
        ""
    };
    rsx! {
        div { class: "flex items-center gap-4",
            ShowPostPicture { image: product.image_source(), class: "size-16" }
            div { class: "min-w-0 flex-1",
                if is_plain {
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "Your product" }
                }
                p { class: "line-clamp-2 break-words text-base font-semibold leading-6 text-foreground", "{product.title}" }
                if let Some(price) = price {
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{price}{suffix}" }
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
            if let Some(image) = image.filter(|_| !is_broken()).map(build_small_source) {
                img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
            } else {
                ShowIcon { name: IconName::ShoppingBag, class: "size-6" }
            }
        }
    }
}
