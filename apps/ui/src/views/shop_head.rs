use dioxus::prelude::*;

use crate::api::shop_types::ShopSummary;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::stat_card::ShowStatCard;
use crate::views::bookmark_drafts::build_shop_bookmark;
use crate::views::dates::format_moment;
use crate::views::format::format_count;
use crate::views::format::format_limit_count;
use crate::views::market::use_market;
use crate::views::save_menu::SaveLook;
use crate::views::save_menu::ShowSaveButton;
use crate::views::shop_track::ShowTrackButton;
use crate::views::shop_words::format_shop_line;

const LINE: &str = "text-[0.9375rem] leading-6 text-muted-foreground";
const SITE_LINK: &str = "inline-flex min-h-9 w-fit items-center gap-1.5 rounded-full border \
    border-border px-3 text-sm font-semibold text-foreground hover:bg-muted";

fn find_shop_letter(name: &str) -> String {
    name.chars()
        .find(|letter| letter.is_alphanumeric())
        .unwrap_or('?')
        .to_uppercase()
        .to_string()
}

fn format_country_total(count: i32) -> String {
    if count == 1 {
        return "1 country".to_string();
    }
    format!("{} countries", format_count(i64::from(count)))
}

fn format_product_change(change: Option<i64>) -> String {
    match change {
        Some(change) if change != 0 => format!("{change:+} since the first read"),
        _ => String::new(),
    }
}

#[component]
pub fn ShowShopHead(shop: ShopSummary) -> Element {
    let known = (use_market().known)();
    rsx! {
        section { class: "motion-fade flex flex-col gap-6 rounded-2xl border border-border bg-card p-5 sm:p-7 lg:flex-row lg:items-start lg:justify-between",
            div { class: "flex min-w-0 items-start gap-4 sm:gap-5",
                div { class: "grid size-14 shrink-0 place-items-center rounded-2xl bg-primary/15 text-2xl font-bold text-primary sm:size-16", aria_hidden: "true", "{find_shop_letter(&shop.name)}" }
                div { class: "flex min-w-0 flex-col gap-1",
                    h1 { class: "break-words text-[1.75rem] font-bold leading-9 tracking-tight text-foreground", "{shop.name}" }
                    if let Some(line) = format_shop_line(&shop, &known) {
                        p { class: LINE, "{line}" }
                    }
                    if let Some(moment) = format_moment(&shop.updated_at) {
                        p { class: LINE, "Read {moment}" }
                    }
                    a { class: "{SITE_LINK} mt-2", href: "https://{shop.domain}", target: "_blank", rel: "noopener noreferrer",
                        span { class: "min-w-0 break-all", "{shop.domain}" }
                        ShowIcon { name: IconName::ExternalLink, class: "size-3.5 shrink-0" }
                    }
                }
            }
            div { class: "flex shrink-0 flex-col gap-2 sm:w-80",
                ShowTrackButton { id: shop.id.clone(), name: shop.name.clone(), is_tracked: shop.is_tracked, is_wide: true }
                ShowSaveButton { draft: build_shop_bookmark(&shop), look: SaveLook::Wide }
                p { class: "text-sm leading-5 text-muted-foreground", "Follow it to see its new ads and new products on Home" }
            }
        }
    }
}

#[component]
pub fn ShowShopStats(shop: ShopSummary) -> Element {
    let products = shop.product_count.map(format_count);
    let countries = shop.ship_country_count.filter(|count| *count > 0);
    rsx! {
        div { class: "motion-stagger grid grid-cols-2 gap-3 lg:grid-cols-4",
            if let Some(products) = products {
                ShowStatCard { label: "Products", value: products, icon: IconName::ShoppingBag, detail: format_product_change(shop.product_change) }
            }
            ShowStatCard { label: "New in 30 days", value: format_limit_count(shop.launch_count), icon: IconName::SquarePlus }
            if let Some(ads) = shop.ad_count {
                ShowStatCard { label: "Ads", value: format_count(ads), icon: IconName::Megaphone }
            }
            if let Some(count) = countries {
                ShowStatCard { label: "Sends to", value: format_country_total(count), icon: IconName::Globe }
            }
        }
    }
}
