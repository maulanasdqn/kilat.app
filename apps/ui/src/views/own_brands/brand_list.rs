use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::own_brand_calls::load_own_brands;
use crate::api::own_brand_calls::open_own_brand;
use crate::api::own_brand_types::OwnBrand;
use crate::api::own_brand_types::OwnBrands;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::browser::open_address;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::own_brands::brand_mark::ShowBrandMark;
use crate::views::own_brands::brand_words::format_brand_line;
use crate::views::own_brands::brand_words::format_brand_name;
use crate::views::own_brands::brand_words::format_limit;
use crate::views::own_brands::brand_words::is_waiting;
use crate::views::own_brands::brand_words::list_credit_lines;
use crate::views::own_brands::remove_brand::ShowRemoveBrand;
use crate::views::own_brands::removed_card::ShowRemovedCard;
use crate::views::plan::OUTLINE;

const CARD: &str =
    "flex w-full cursor-pointer items-center gap-4 rounded-lg border-2 bg-muted p-4 \
    text-left outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-default";

#[component]
pub fn ShowOwnBrands(remove: String) -> Element {
    let answer = use_api(load_own_brands);
    let found = answer.read().clone();
    let is_loading = found.is_none() && !remove.is_empty();
    let removable = found.as_ref().and_then(|found| {
        let page = found.as_ref().ok()?;
        let brand = page.find_removable(&remove)?.clone();
        Some((brand, page.last_day.clone()))
    });
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-5",
            if let Some((brand, last_day)) = removable {
                ShowRemoveBrand { brand, last_day }
            } else if is_loading {
                ShowLoadingRows {}
            } else {
                ShowBrandList { found }
            }
        }
    }
}

#[component]
fn ShowBrandList(found: Option<Result<OwnBrands, ApiError>>) -> Element {
    rsx! {
            ShowBackLink { to: Route::Dashboard {}, label: "Back" }
            div { class: "flex flex-col gap-1",
                h1 { class: "text-3xl font-bold tracking-tight text-foreground", "Your brands" }
                p { class: "text-base leading-6 text-muted-foreground", "Tap a brand to open it" }
            }
            match found {
                None => rsx! {
                    div { class: "skeleton h-20 rounded-lg" }
                    div { class: "skeleton h-20 rounded-lg" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(page)) => rsx! { ShowBrandCards { page } },
            }
    }
}

fn find_brand_page(brand: &OwnBrand) -> Route {
    if brand.name.is_some() && !brand.is_in_setup {
        Route::Dashboard {}
    } else {
        Route::Welcome {}
    }
}

#[component]
fn ShowBrandCards(page: OwnBrands) -> Element {
    let attempt = use_attempt();
    let has_place = page.has_place();
    let can_choose = use_session().can_choose_plan();
    let credits = list_credit_lines(&page);
    let full = page.limit.filter(|_| !has_place).map(format_limit);
    rsx! {
        div { class: "flex flex-col gap-3",
            for brand in page.brands {
                ShowBrandCard { key: "{brand.id}", brand, attempt }
            }
            for brand in page.removed {
                ShowRemovedCard { key: "{brand.id}", brand, full: full.clone(), attempt }
            }
        }
        ShowActionBar {
            ShowMainPart {
                ShowProblemBox { attempt }
                if page.can_choose {
                    Link { to: Route::BrandChoice {}, class: OUTLINE, "Choose which brand stays" }
                }
                if has_place {
                    Link { to: Route::NewBrand {}, class: OUTLINE, "Add a brand" }
                }
            }
            if let Some(line) = full.filter(|_| page.can_remove) {
                p { class: "text-center text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{line}" }
            }
            for line in credits {
                p { key: "{line.text}", class: "text-center text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{line.text}" }
                if line.has_plans_link && can_choose {
                    Link { to: Route::Plans {}, class: TEXT_LINK, "See the plans" }
                }
            }
        }
    }
}

#[component]
fn ShowBrandCard(brand: OwnBrand, attempt: Attempt) -> Element {
    let name = format_brand_name(brand.name.as_deref()).to_string();
    let line = format_brand_line(&brand);
    let is_open = brand.is_open;
    let border = if is_open {
        "border-foreground"
    } else {
        "border-muted hover:border-foreground/40"
    };
    let tone = if is_waiting(&brand) {
        "text-warning"
    } else {
        "text-muted-foreground"
    };
    let page = find_brand_page(&brand);
    let id = brand.id;
    let open = move |_| {
        let (id, page) = (id.clone(), page.clone());
        if is_open {
            navigator().push(page);
            return;
        }
        attempt.start(async move {
            open_own_brand(&id).await?;
            open_address(&page.to_string());
            Ok(())
        });
    };
    rsx! {
        button { r#type: "button", class: "{CARD} {border}", aria_current: is_open.then_some("true"), disabled: attempt.is_running(), onclick: open,
            ShowBrandMark { name: name.clone(), color: brand.color }
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "break-words text-lg font-bold leading-[1.5625rem] text-foreground", "{name}" }
                span { class: "text-[0.9375rem] leading-[1.375rem] {tone}", "{line}" }
            }
        }
    }
}
