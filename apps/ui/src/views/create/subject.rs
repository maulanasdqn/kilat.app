use dioxus::prelude::*;

use crate::api::own_types::BrandSubject;
use crate::api::post_types::PostRequest;
use crate::views::account::fields::FIELD;
use crate::views::create::own_picture::ShowOwnPictures;
use crate::views::create::site_picture::ShowSitePictures;

const PART_TITLE: &str = "text-base font-semibold text-foreground";
const TEXT_BUTTON: &str =
    "h-11 shrink-0 cursor-pointer px-1 text-base font-semibold text-foreground hover:underline";

#[component]
pub fn ShowBrandSubject(
    subject: BrandSubject,
    draft: Signal<PostRequest>,
    #[props(default = true)] has_picture: bool,
) -> Element {
    let mut is_open = use_signal(|| false);
    let text = draft.read().product_text.clone();
    let text = text.unwrap_or_else(|| subject.text.clone());
    let price = subject.price.clone();
    let has_price = !price.is_empty() && !draft.read().has_no_price;
    rsx! {
        section { class: "flex flex-col gap-3", aria_label: "About",
            if is_open() || subject.text.is_empty() {
                label { r#for: "product-text", class: PART_TITLE, "About" }
                input { id: "product-text", class: FIELD, r#type: "text", maxlength: 200, value: "{text}",
                    oninput: move |event| draft.write().product_text = Some(event.value()) }
                if has_price {
                    ShowPriceLine { price, draft }
                }
            } else {
                h2 { class: PART_TITLE, "About" }
                div { class: "flex items-center gap-4 rounded-lg bg-muted px-4 py-3",
                    div { class: "min-w-0 flex-1",
                        p { class: "line-clamp-2 break-words text-base font-semibold leading-6 text-foreground", "{text}" }
                        if has_price {
                            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{price} on your site" }
                        }
                    }
                    button { r#type: "button", class: TEXT_BUTTON, aria_label: "Change what the post is about", onclick: move |_| is_open.set(true), "Change" }
                }
            }
        }
        if has_picture {
            ShowSubjectPictures { subject, draft }
        }
    }
}

#[component]
fn ShowSubjectPictures(subject: BrandSubject, draft: Signal<PostRequest>) -> Element {
    if !subject.site_pictures.is_empty() {
        return rsx! {
            ShowSitePictures { subject, draft }
        };
    }
    rsx! {
        section { class: "flex flex-col gap-3", aria_label: "Picture",
            h2 { class: PART_TITLE, "Picture" }
            ShowOwnPictures { pictures: subject.list_keys(), draft }
        }
    }
}

#[component]
fn ShowPriceLine(price: String, draft: Signal<PostRequest>) -> Element {
    rsx! {
        div { class: "flex items-center justify-between gap-4",
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{price} on your site" }
            button { r#type: "button", class: TEXT_BUTTON, onclick: move |_| draft.write().has_no_price = true, "Remove the price" }
        }
    }
}
