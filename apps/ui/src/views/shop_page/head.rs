use dioxus::prelude::*;

use crate::api::shop_figures::SiteStack;
use crate::api::shop_types::ShopSummary;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::bookmark_drafts::build_shop_bookmark;
use crate::views::dates::format_moment;
use crate::views::format::format_count;
use crate::views::market::use_market;
use crate::views::save_menu::SaveLook;
use crate::views::save_menu::ShowSaveButton;
use crate::views::shop_detail::sales::ShowSalesButton;
use crate::views::shop_track::ShowTrackButton;
use crate::views::shop_words::find_country_name;
use crate::views::shop_words::format_first_capital;
use crate::views::shop_words::format_shop_age;

const LABEL: &str = "text-[0.9375rem] text-muted-foreground";
const SOCIAL_LINK: &str =
    "inline-flex h-6 items-center rounded-md border border-border px-2 text-[0.9375rem] \
    text-foreground hover:bg-muted";
const VALUE: &str =
    "flex flex-wrap items-center gap-x-2 gap-y-1 text-base font-medium text-foreground";
const SALES: &str =
    "inline-flex h-11 shrink-0 cursor-pointer items-center justify-center rounded-lg \
    border border-border px-4 text-[0.9375rem] font-semibold text-foreground hover:bg-muted";
const MOST_NICHES: usize = 3;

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

#[component]
pub fn ShowShopHead(shop: ShopSummary) -> Element {
    rsx! {
        div { class: "motion-fade flex flex-wrap items-center justify-between gap-4",
            div { class: "flex min-w-0 max-w-full flex-wrap items-center gap-3",
                div { class: "grid size-10 shrink-0 place-items-center rounded-lg bg-primary text-lg font-bold text-primary-foreground", aria_hidden: "true", "{find_shop_letter(&shop.name)}" }
                div { class: "flex min-w-0 flex-1 basis-40 flex-col sm:flex-none sm:basis-auto",
                    h1 { class: "truncate text-[0.9375rem] font-semibold leading-6 text-foreground", "{shop.name}" }
                    a { class: "inline-flex w-fit max-w-full items-center gap-1 text-[0.9375rem] text-muted-foreground underline decoration-border underline-offset-4 hover:text-foreground", href: "https://{shop.domain}", target: "_blank", rel: "noopener noreferrer",
                        span { class: "truncate", "{shop.domain}" }
                        ShowIcon { name: IconName::ExternalLink, class: "size-3.5" }
                    }
                }
                div { class: "flex basis-full items-center gap-2 sm:ml-1 sm:basis-auto",
                    ShowSaveButton { draft: build_shop_bookmark(&shop), look: SaveLook::Icon }
                    ShowTrackButton { id: shop.id.clone(), name: shop.name.clone(), is_tracked: shop.is_tracked }
                    ShowSalesButton { shop_id: shop.id.clone(), class: SALES }
                }
            }
            if let Some(moment) = format_moment(&shop.updated_at) {
                span { class: "inline-flex h-8 items-center gap-2 rounded-full border border-border bg-card px-3 text-[0.9375rem] text-muted-foreground",
                    ShowIcon { name: IconName::Clock, class: "size-4" }
                    "Read {moment}"
                }
            }
        }
    }
}

#[component]
pub fn ShowShopFacts(shop: ShopSummary) -> Element {
    let known = (use_market().known)();
    let niches: Vec<String> = shop
        .niches
        .iter()
        .take(MOST_NICHES)
        .map(|name| format_first_capital(name))
        .collect();
    let country = find_country_name(&shop, &known);
    let countries = shop.ship_country_count.filter(|count| *count > 0);
    rsx! {
        dl { class: "flex flex-wrap gap-x-10 gap-y-3",
            if !niches.is_empty() {
                ShowShopFact { label: "Niche",
                    for (place, niche) in niches.into_iter().enumerate() {
                        if place > 0 { span { class: "text-muted-foreground", aria_hidden: "true", "·" } }
                        span { "{niche}" }
                    }
                }
            }
            if let Some(country) = country {
                ShowShopFact { label: "Country", span { {country.trim_start_matches("the ").to_string()} } }
            }
            if let Some(count) = countries {
                ShowShopFact { label: "Sends to", span { "{format_country_total(count)}" } }
            }
            if let Some(age) = shop.age_days.map(format_shop_age) {
                ShowShopFact { label: "Age", span { "{age}" } }
            }
            if !shop.currency.is_empty() {
                ShowShopFact { label: "Currency", span { "{shop.currency}" } }
            }
            if let Some(ads) = shop.ad_count {
                ShowShopFact { label: "Ads", span { class: "tabular-nums", "{format_count(ads)}" } }
            }
            ShowStackFacts { stack: shop.stack.clone().unwrap_or_default() }
        }
    }
}

#[component]
fn ShowStackFacts(stack: SiteStack) -> Element {
    rsx! {
        if let Some(theme) = stack.theme.clone() {
            ShowShopFact { label: "Theme", span { "{theme}" } }
        }
        if !stack.socials.is_empty() {
            ShowShopFact { label: "Social media",
                for link in stack.socials.clone() {
                    a { key: "{link.network}", class: SOCIAL_LINK, href: "{link.url}", target: "_blank", rel: "noopener noreferrer", "{link.network}" }
                }
            }
        }
    }
}

#[component]
fn ShowShopFact(label: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            dt { class: LABEL, "{label}" }
            dd { class: VALUE, {children} }
        }
    }
}
