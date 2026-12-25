use dioxus::prelude::*;

use crate::api::brand_types::BrandNews;
use crate::api::brand_types::BrandsWeek;
use crate::api::brand_types::NewsState;
use crate::api::brand_types::ProductsWeek;
use crate::api::brand_types::Week;
use crate::api::client::ApiError;
use crate::api::session::use_session;
use crate::api::shop_types::WaitingShop;
use crate::api::shop_types::WaitingState;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_list::ShowAdGrid;
use crate::views::ad_words::find_small_image;
use crate::views::ads::build_new_ads_route;
use crate::views::format::format_noun_count;
use crate::views::home_ads::ShowHomeAds;
use crate::views::home_closed::ShowClosedAds;
use crate::views::home_parts::ShowHomeSection;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::use_market;
use crate::views::waiting_shops::use_waiting_shops;
use crate::views::week_words::format_failed;
use crate::views::week_words::format_look;
use crate::views::week_words::format_news_title;
use crate::views::week_words::format_no_new_ads;
use crate::views::week_words::format_open_detail;
use crate::views::week_words::format_products_title;

const FEW_ADS: i64 = 3;

pub fn has_news(week: &Week) -> bool {
    let mut rows = week.brands.rows.iter();
    week.products.total > 0 || rows.any(|row| row.state == NewsState::New)
}

#[component]
fn ShowUnreadShops() -> Element {
    let version = use_signal(|| 0);
    let rows = use_waiting_shops(version, EventHandler::new(|()| {}))();
    let is_unread = |row: &&WaitingShop| row.state == WaitingState::Failed;
    let count = rows.iter().filter(is_unread).count();
    if count == 0 {
        return rsx! {};
    }
    let count = format_noun_count(i64::try_from(count).unwrap_or(i64::MAX), "shop");
    rsx! {
        Link { to: Route::Brands { list: ListQuery::default() }, class: "flex min-h-11 items-center justify-between gap-3 text-[0.9375rem] leading-6 text-muted-foreground hover:text-foreground",
            "kilat cannot read {count}"
            ShowIcon { name: IconName::ChevronRight, class: "size-5 shrink-0" }
        }
    }
}

#[component]
pub fn ShowWeek(week: Option<Result<Week, ApiError>>) -> Element {
    let week = match week {
        None => return rsx! { ShowLoadingRows {} },
        Some(Err(error)) => return rsx! { ShowErrorText { error } },
        Some(Ok(week)) => week,
    };
    let failed = format_failed(week.failed_since.as_ref());
    let quiet = if failed.is_none() && !week.is_looking {
        format_no_new_ads(week.products.looked_at.as_ref())
    } else {
        String::new()
    };
    let has_brands = !week.brands.rows.is_empty();
    let has_open_ads = week.has_open_ads;
    rsx! {
        if let Some(failed) = failed {
            p { role: "status", class: "text-[0.9375rem] leading-6 text-warning", "{failed}" }
        }
        if week.is_looking {
            p { role: "status", class: "flex items-center gap-3 text-base leading-6 text-foreground",
                ShowIcon { name: IconName::Loader, class: "size-4 shrink-0 animate-spin" }
                "Looking for new ads now"
            }
        }
        if has_brands {
            ShowBrandsWeek { week: week.brands.clone(), has_open_ads }
        }
        ShowUnreadShops {}
        if !has_open_ads {
            ShowClosedAds { week: week.products.clone() }
        } else if week.products.total > 0 {
            ShowProductsWeek { week: week.products.clone(), has_look: !has_brands }
        }
        if has_open_ads && week.products.total < FEW_ADS {
            ShowHomeAds { key: "{week.is_looking}", detail: if week.products.total == 0 { quiet } else { String::new() } }
        }
    }
}

#[component]
fn ShowBrandsWeek(week: BrandsWeek, has_open_ads: bool) -> Element {
    rsx! {
        ShowHomeSection { title: "Your competitors", detail: format_look(week.looked_at.as_ref()), to: Route::Brands { list: ListQuery::default() }, link_label: "All brands",
            div { class: "flex flex-col gap-4",
                for row in week.rows {
                    ShowNewsRow { key: "{row.brand}", row, has_open_ads }
                }
            }
        }
    }
}

fn build_news_route(row: &BrandNews) -> Route {
    match &row.ad {
        Some(ad) if row.state != NewsState::New || row.ad_count == 1 => {
            Route::AdPage { id: ad.id.clone() }
        }
        _ => build_new_ads_route(&row.brand),
    }
}

#[component]
fn ShowNewsRow(row: BrandNews, has_open_ads: bool) -> Element {
    let can_choose_plan = use_session().can_choose_plan();
    let to = match (has_open_ads, can_choose_plan) {
        (true, _) => build_news_route(&row),
        (false, true) => Route::Plans {},
        (false, false) => Route::Credits {},
    };
    let detail = format_open_detail(&row, has_open_ads);
    let place = row
        .ad
        .as_ref()
        .and_then(|ad| use_market().find_far_place(ad));
    let image = row.ad.as_ref().and_then(find_small_image);
    rsx! {
        Link { to, class: "group flex items-center gap-4 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring",
            div { class: "grid size-18 shrink-0 place-items-center overflow-hidden rounded-lg bg-muted text-muted-foreground",
                if let Some(image) = image {
                    img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer" }
                } else {
                    ShowIcon { name: IconName::Megaphone, class: "size-6" }
                }
            }
            div { class: "min-w-0",
                p { class: "text-base font-semibold text-foreground group-hover:underline", "{format_news_title(&row)}" }
                p { class: "line-clamp-2 text-[0.9375rem] leading-6 text-muted-foreground", "{detail}" }
                if let Some(place) = place {
                    p { class: "text-sm leading-5 text-muted-foreground", "{place}" }
                }
            }
        }
    }
}

#[component]
fn ShowProductsWeek(week: ProductsWeek, has_look: bool) -> Element {
    let detail = if has_look {
        format_look(week.looked_at.as_ref())
    } else {
        String::new()
    };
    let list = ListQuery {
        search: week.product_type.clone().unwrap_or_default(),
        extra: "sort=newest&media=all&min_days=0".to_string(),
        ..ListQuery::default()
    };
    let title = format_products_title(&week);
    let ads: Vec<_> = week.items.into_iter().map(|row| row.ad).collect();
    rsx! {
        ShowHomeSection { title, detail, to: Route::Ads { list }, link_label: "See all",
            ShowAdGrid { ads }
        }
    }
}
