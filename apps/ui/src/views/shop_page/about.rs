use dioxus::prelude::*;

use super::carousel::ShowPanelTitle;
use super::carousel::PANEL;
use crate::api::shop_figures::PriceSpread;
use crate::api::shop_types::ShopSummary;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::format::format_count;
use crate::views::format::format_limit_count;
use crate::views::format::format_price;

fn format_average(prices: &PriceSpread, shop: &ShopSummary) -> String {
    let price = format_price(Some(prices.average), &shop.currency);
    match shop.product_count {
        Some(count) if count > prices.priced_count => {
            format!(
                "{price} from {} products",
                format_count(prices.priced_count)
            )
        }
        _ => price,
    }
}

#[component]
pub fn ShowNoAds() -> Element {
    rsx! {
        section { class: PANEL,
            ShowPanelTitle { icon: IconName::Megaphone, title: "Top ads" }
            div { class: "grid min-h-40 place-items-center rounded-xl border border-dashed border-border px-6 text-center",
                div { class: "flex flex-col items-center gap-1.5",
                    ShowIcon { name: IconName::Megaphone, class: "size-5 text-muted-foreground" }
                    p { class: "text-[0.8125rem] font-medium text-foreground", "kilat found no ad of this shop yet" }
                    p { class: "text-xs text-muted-foreground", "Its ads show here when kilat finds them" }
                }
            }
        }
    }
}

#[component]
pub fn ShowShopAbout(shop: ShopSummary, prices: Option<PriceSpread>) -> Element {
    let text = shop
        .description
        .clone()
        .filter(|text| !text.trim().is_empty());
    rsx! {
        aside { class: PANEL, aria_label: "About this shop",
            ShowPanelTitle { icon: IconName::Store, title: "About this shop" }
            p { class: "line-clamp-6 break-words text-[0.8125rem] leading-5 text-muted-foreground",
                {text.unwrap_or_else(|| "The shop does not give a description".to_string())}
            }
            dl { class: "mt-auto divide-y divide-border text-[0.8125rem]",
                ShowAboutRow { label: "New in 30 days", value: format_limit_count(shop.launch_count) }
                if let Some(prices) = prices {
                    ShowAboutRow { label: "Price range", value: format!("{} to {}", format_price(Some(prices.lowest), &shop.currency), format_price(Some(prices.highest), &shop.currency)) }
                    ShowAboutRow { label: "Average price", value: format_average(&prices, &shop) }
                }
            }
            a { class: "inline-flex h-8 w-fit items-center gap-1.5 rounded-full border border-border px-3 text-xs font-medium text-foreground hover:bg-muted", href: "https://{shop.domain}", target: "_blank", rel: "noopener noreferrer",
                "Open {shop.domain}"
                ShowIcon { name: IconName::ExternalLink, class: "size-3.5" }
            }
        }
    }
}

#[component]
fn ShowAboutRow(label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "flex h-9 items-center justify-between gap-3",
            dt { class: "text-muted-foreground", "{label}" }
            dd { class: "font-medium tabular-nums text-foreground", "{value}" }
        }
    }
}
