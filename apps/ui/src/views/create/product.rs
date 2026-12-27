use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::media::build_small_source;
use crate::api::own_types::OwnProducts;
use crate::api::post_types::PostProduct;
use crate::api::post_types::PostRequest;
use crate::browser::wait_for_millis;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::create::product_sheet::ShowProductSheet;
use crate::views::create::request::has_own_product;
use crate::views::create::subject::ShowBrandSubject;
use crate::views::create::team_key::use_team_key;
use crate::views::paged_list::encode_query_value;

static IS_LIST_WANTED: GlobalSignal<bool> = Signal::global(|| false);
const POLL_MILLIS: u32 = 4_000;
const BOX: &str = "rounded-lg bg-muted p-5";
const TYPE_MILLIS: u32 = 500;

pub fn open_product_list() {
    *IS_LIST_WANTED.write() = true;
}

fn build_products_path(
    ad_id: Option<&String>,
    (idea, chosen): &(String, Option<String>),
) -> String {
    let mut path = format!("/posts/products?text={}", encode_query_value(idea));
    for (name, id) in [("ad_id", ad_id), ("product_id", chosen.as_ref())] {
        if let Some(id) = id {
            path = format!("{path}&{name}={id}");
        }
    }
    path
}

pub fn use_own_products(
    ad_id: Option<String>,
    draft: Signal<PostRequest>,
) -> Signal<Option<OwnProducts>> {
    use_fit_products((ad_id, String::new()), draft)
}

pub fn use_fit_products(
    (ad_id, subject): (Option<String>, String),
    draft: Signal<PostRequest>,
) -> Signal<Option<OwnProducts>> {
    let mut own = use_signal(|| None);
    let team = use_team_key();
    let wanted = use_memo(move || {
        let draft = draft.read();
        let idea = draft.idea.clone().unwrap_or_default();
        let text = format!("{subject} {}", idea.trim());
        (text.trim().to_string(), draft.product_id.clone())
    });
    use_resource(move || {
        team();
        let path = build_products_path(ad_id.as_ref(), &wanted());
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

fn find_chosen(
    own: &OwnProducts,
    (last, draft): (Option<PostProduct>, &PostRequest),
) -> Option<PostProduct> {
    let mut rows = last.iter().chain(&own.products);
    let picked = rows.find(|row| row.id == draft.product_id);
    picked.or(own.products.first()).cloned()
}

#[component]
pub fn ShowProductChoice(
    own: OwnProducts,
    draft: Signal<PostRequest>,
    #[props(default)] is_plain: bool,
    #[props(default = true)] has_picture: bool,
) -> Element {
    let mut is_open = use_signal(|| IS_LIST_WANTED.with_mut(std::mem::take));
    let mut last = use_signal(|| None::<PostProduct>);
    let chosen = find_chosen(&own, (last(), &draft.read()));
    let set_product = move |product: PostProduct| {
        is_open.set(false);
        draft.write().product_id.clone_from(&product.id);
        last.set(Some(product));
    };
    let is_waiting = own.is_reading && !has_own_product(&draft.read());
    if chosen.is_none() && !is_waiting {
        return rsx! {
            ShowBrandSubject { subject: own.subject.clone(), draft, has_picture }
        };
    }
    let is_line = is_plain && chosen.is_some();
    let look = if is_line { "" } else { BOX };
    rsx! {
        section { class: "flex flex-col gap-4 {look}", aria_label: "Your product",
            if !is_line {
                h2 { class: "text-lg font-bold leading-7 text-foreground", "Your product and its picture" }
            }
            if is_waiting {
                p { role: "status", class: "text-[0.9375rem] leading-6 text-muted-foreground", "kilat reads your products, then it writes your post" }
            }
            if let Some(product) = chosen {
                ShowChosenRow { product, is_plain, has_choice: own.count > 0, on_open: move |()| is_open.set(true) }
            }
            if is_open() {
                ShowProductSheet { on_choice: set_product, on_close: move |()| is_open.set(false) }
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
pub fn ShowProductRow(
    product: PostProduct,
    #[props(default)] is_own: bool,
    #[props(default)] is_plain: bool,
) -> Element {
    let suffix = if is_own && !is_plain {
        " on your shop"
    } else {
        ""
    };
    let line = product.format_line(suffix);
    let look = if product.is_sold_out {
        "font-semibold text-brand"
    } else {
        "text-muted-foreground"
    };
    rsx! {
        div { class: "flex items-center gap-4",
            ShowPostPicture { image: product.image_source(), class: "size-16" }
            div { class: "min-w-0 flex-1",
                if is_plain {
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "Your product" }
                }
                p { class: "line-clamp-2 break-words text-base font-semibold leading-6 text-foreground", "{product.title}" }
                if let Some(line) = line {
                    p { class: "text-[0.9375rem] leading-6 {look}", "{line}" }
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
