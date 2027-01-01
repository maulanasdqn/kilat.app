use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::types::Product;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::product_grid::ShowProductImage;
use crate::views::product_words::format_offer;
use crate::views::publish::SECOND;
use crate::views::shop_detail::sales::ShowSalesButton;

const ROW: &str = "flex items-center gap-4 rounded-lg bg-muted outline-none hover:bg-muted/70 focus-visible:ring-2 focus-visible:ring-ring";

#[component]
pub fn ShowLandingRow(ad: Ad, product: Option<Product>) -> Element {
    let Some(landing) = ad.landing_url.clone() else {
        return rsx! {};
    };
    let space = if product.is_some() {
        "py-3 pl-3 pr-4"
    } else {
        "p-4"
    };
    let domain = ad.landing_domain.clone().unwrap_or_default();
    let offer = product.as_ref().map_or(domain, format_offer);
    rsx! {
        div { class: "flex flex-col gap-2",
            a { class: "{ROW} {space}", href: "{landing}", target: "_blank", rel: "noopener noreferrer",
                if let Some(product) = product {
                    div { class: "size-18 shrink-0 overflow-hidden rounded-lg bg-background", ShowProductImage { product } }
                }
                div { class: "min-w-0 flex-1",
                    p { class: "text-base font-semibold leading-6 text-foreground", "See where it leads" }
                    p { class: "line-clamp-2 break-words text-base leading-6 text-muted-foreground", "{offer}" }
                }
                ShowIcon { name: IconName::ExternalLink, class: "size-5 shrink-0 text-muted-foreground" }
            }
            if let Some((id, sales_id)) = ad.shop_id.clone().map(|id| (id.clone(), id)) {
                Link { to: Route::ShopDetail { id }, class: "{ROW} p-4 text-base font-semibold text-foreground",
                    span { class: "flex-1", "See the shop and its products" }
                    ShowIcon { name: IconName::ChevronRight, class: "size-5 text-muted-foreground" }
                }
                ShowSalesButton { shop_id: sales_id, class: SECOND }
            }
        }
    }
}
