use dioxus::prelude::*;

use crate::api::shop_types::ShopSummary;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ads::build_brand_route;
use crate::views::format::format_count;
use crate::views::list_query::ListQuery;

const ITEM: &str = "flex min-h-10 items-center gap-3 rounded-lg px-3 text-[0.9375rem] font-medium";
const QUIET: &str = "text-muted-foreground hover:bg-muted hover:text-foreground";
const GROUP: &str =
    "mt-5 mb-1 px-3 text-[0.9375rem] font-semibold tracking-wider text-muted-foreground uppercase";

#[component]
pub fn ShowShopMenu(shop: ShopSummary) -> Element {
    let products = shop.product_count.map(format_count).unwrap_or_default();
    let ads = shop.ad_count.map(format_count).unwrap_or_default();
    rsx! {
        nav { aria_label: "Shop pages", class: "hidden flex-col rounded-2xl border border-border bg-card p-3 lg:sticky lg:top-6 lg:flex",
            Link { to: Route::Shops { list: ListQuery::default() }, class: "{ITEM} mb-3 text-foreground hover:bg-muted",
                ShowIcon { name: IconName::ChevronLeft, class: "size-4" }
                "Shops"
            }
            span { class: "{ITEM} bg-muted text-foreground", aria_current: "page",
                ShowIcon { name: IconName::Compass, class: "size-4" }
                "Overview"
            }
            ShowMenuLink { to: Route::ShopProducts { id: shop.id.clone() }, icon: IconName::ShoppingBag, label: "Products", count: products }
            p { class: GROUP, "Advertising" }
            ShowMenuLink { to: build_brand_route(&shop.name), icon: IconName::Megaphone, label: "Ads", count: ads }
            p { class: GROUP, "Shop" }
            a { class: "{ITEM} {QUIET}", href: "https://{shop.domain}", target: "_blank", rel: "noopener noreferrer",
                ShowIcon { name: IconName::Globe, class: "size-4" }
                span { class: "flex-1", "Its site" }
                ShowIcon { name: IconName::ExternalLink, class: "size-3.5" }
            }
        }
    }
}

#[component]
fn ShowMenuLink(to: Route, icon: IconName, label: &'static str, count: String) -> Element {
    rsx! {
        Link { to, class: "{ITEM} {QUIET}",
            ShowIcon { name: icon, class: "size-4" }
            span { class: "flex-1", "{label}" }
            span { class: "text-[0.9375rem] tabular-nums", "{count}" }
        }
    }
}
