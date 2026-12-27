use dioxus::prelude::*;

use crate::api::brand_types::FollowedBrand;
use crate::api::brand_types::NewsState;
use crate::api::rival_types::RivalPage;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ads::build_brand_route;
use crate::views::brand_rows::FollowState;
use crate::views::brand_rows::ShowFollowButton;
use crate::views::format::format_count;
use crate::views::format::format_noun_count;
use crate::views::rival_words::format_rival_look;

const TITLE: &str = "truncate text-lg font-semibold leading-6 text-foreground";
const PILL: &str = "inline-flex min-h-10 items-center gap-1.5 rounded-full border border-border \
    px-4 text-sm font-semibold text-foreground hover:bg-muted";

fn find_brand_letter(name: &str) -> String {
    name.chars()
        .find(|letter| letter.is_alphanumeric())
        .unwrap_or('?')
        .to_uppercase()
        .to_string()
}

fn build_follow_row(page: &RivalPage) -> FollowedBrand {
    FollowedBrand {
        brand: page.brand.clone(),
        shop_id: page.shop.as_ref().map(|shop| shop.id.clone()),
        landing_domain: page.landing_domain.clone(),
        ad_count: page.total,
        longest_days: None,
        launch_count: None,
    }
}

#[component]
pub fn ShowRivalHead(page: RivalPage, on_change: EventHandler<()>) -> Element {
    let state = if page.is_followed {
        FollowState::Following
    } else {
        FollowState::Open
    };
    let look = format_rival_look(&page.look);
    let tone = if page.look.state == NewsState::Failed {
        "text-warning"
    } else {
        "text-muted-foreground"
    };
    rsx! {
        div { class: "motion-fade flex flex-col gap-4",
            div { class: "flex flex-wrap items-center gap-3",
                div { class: "grid size-12 shrink-0 place-items-center rounded-xl bg-primary text-xl font-bold text-primary-foreground", aria_hidden: "true", "{find_brand_letter(&page.brand)}" }
                div { class: "flex min-w-0 flex-col",
                    h1 { class: TITLE, "{page.brand}" }
                    if let Some(domain) = &page.landing_domain {
                        p { class: "truncate text-sm text-muted-foreground", "{domain}" }
                    }
                }
                div { class: "ml-1", ShowFollowButton { key: "{page.is_followed}", row: build_follow_row(&page), state, on_change } }
            }
            if !look.is_empty() {
                p { role: "status", class: "text-sm leading-5 {tone}", "{look}" }
            }
            ShowRivalLinks { page }
        }
    }
}

#[component]
fn ShowRivalLinks(page: RivalPage) -> Element {
    let shop = page.shop.clone();
    if page.total == 0 && shop.is_none() {
        return rsx! {};
    }
    rsx! {
        div { class: "flex flex-wrap gap-2",
            if page.total > 0 {
                Link { to: build_brand_route(&page.brand), class: PILL,
                    ShowIcon { name: IconName::Megaphone, class: "size-4" }
                    "See all {format_noun_count(page.total, \"ad\")}"
                }
            }
            if let Some(shop) = shop {
                Link { to: Route::ShopDetail { id: shop.id }, class: PILL,
                    ShowIcon { name: IconName::Store, class: "size-4" }
                    "See what they sell"
                }
            }
        }
    }
}

#[component]
pub fn ShowRivalStats(page: RivalPage) -> Element {
    let drops = page.shop.as_ref().map(|shop| shop.drop_count);
    rsx! {
        dl { class: "flex flex-wrap gap-x-12 gap-y-4",
            ShowRivalFact { label: "Ads", value: format_count(page.total) }
            ShowRivalFact { label: "Live today", value: format_count(page.ads.live_count) }
            ShowRivalFact { label: "New this week", value: format_count(page.ads.new.count) }
            ShowRivalFact { label: "More than 60 days", value: format_count(page.ads.long.count) }
            if let Some(drops) = drops {
                ShowRivalFact { label: "Lower prices", value: format_count(drops) }
            }
        }
    }
}

#[component]
fn ShowRivalFact(label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            dt { class: "text-sm text-muted-foreground", "{label}" }
            dd { class: "text-xl font-semibold tabular-nums text-foreground", "{value}" }
        }
    }
}
