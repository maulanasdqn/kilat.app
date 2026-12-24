use dioxus::prelude::*;

use crate::api::types::Product;
use crate::ui::badge::BadgeVariant;
use crate::ui::badge::ShowBadge;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::format::format_optional_count;
use crate::views::format::format_price;
use crate::views::format::format_source;

const HEAD: &str =
    "p-3 text-left text-xs font-medium uppercase tracking-wide text-muted-foreground";

#[component]
pub fn ShowProductTable(
    products: Vec<Product>,
    #[props(default)] on_select: EventHandler<Product>,
) -> Element {
    rsx! {
        div { class: "overflow-x-auto",
            table { class: "w-full text-sm",
                thead {
                    tr { class: "border-b border-border bg-muted/30",
                        th { class: HEAD, "Product" }
                        th { class: "{HEAD} hidden md:table-cell", "Source" }
                        th { class: "{HEAD} text-right", "Price" }
                        th { class: "{HEAD} text-right", "Sold in total" }
                        th { class: "{HEAD} hidden text-right sm:table-cell", "Rating" }
                        th { class: HEAD }
                    }
                }
                tbody { class: "motion-stagger",
                    for product in products {
                        ShowProductRow { key: "{product.id}", product, on_select }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowProductRow(product: Product, on_select: EventHandler<Product>) -> Element {
    let price = format_price(product.price, &product.currency);
    let sold = format_optional_count(product.sold_count);
    let rating = product
        .rating
        .map_or_else(|| "-".to_string(), |value| format!("{value:.1}"));
    let shop = product.shop_name.clone().unwrap_or_default();
    let selected = product.clone();
    rsx! {
        tr {
            class: "cursor-pointer border-b border-border/60 transition-colors hover:bg-muted/60",
            onclick: move |_| on_select.call(selected.clone()),
            td { class: "p-3",
                div { class: "flex items-center gap-3",
                    ShowProductImage { image_url: product.image_source() }
                    div { class: "min-w-0",
                        p { class: "max-w-md truncate text-foreground", title: "{product.title}", "{product.title}" }
                        p { class: "truncate text-xs text-muted-foreground", "{shop}" }
                    }
                }
            }
            td { class: "hidden p-3 md:table-cell",
                ShowBadge { variant: BadgeVariant::Secondary, "{format_source(&product.source)}" }
            }
            td { class: "p-3 text-right tabular-nums text-foreground", "{price}" }
            td { class: "p-3 text-right tabular-nums text-foreground", "{sold}" }
            td { class: "hidden p-3 text-right tabular-nums text-muted-foreground sm:table-cell", "{rating}" }
            td { class: "p-3 text-right", ShowProductLink { url: product.source_url.clone() } }
        }
    }
}

#[component]
fn ShowProductLink(url: String) -> Element {
    rsx! {
        a {
            class: "inline-grid size-8 place-items-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground",
            href: "{url}",
            target: "_blank",
            rel: "noopener noreferrer",
            title: "Open the product page",
            onclick: move |event| event.stop_propagation(),
            ShowIcon { name: IconName::ExternalLink, class: "size-3.5" }
        }
    }
}

#[component]
fn ShowProductImage(image_url: Option<String>) -> Element {
    let frame = "size-10 shrink-0 overflow-hidden rounded-md border border-border bg-muted";
    match image_url {
        Some(url) => rsx! {
            img { class: "{frame} object-cover", src: "{url}", alt: "", loading: "lazy", referrerpolicy: "no-referrer" }
        },
        None => rsx! {
            div { class: "{frame} grid place-items-center text-muted-foreground",
                ShowIcon { name: IconName::ShoppingBag, class: "size-4" }
            }
        },
    }
}
