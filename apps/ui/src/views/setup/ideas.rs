use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::FittingAd;
use crate::api::brand_types::FittingPage;
use crate::api::brand_types::HideRequest;
use crate::api::brand_types::SetupStep;
use crate::api::client::fetch_json;
use crate::api::client::send_quiet;
use crate::api::session::use_api;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::TEXT_LINK;
use crate::views::ad_list::ShowAdPreview;
use crate::views::ad_words::format_ad_run;
use crate::views::ad_words::format_ad_title;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::use_market;
use crate::views::setup::setup_words::format_ideas_title;
use crate::views::setup::setup_words::format_reason;
use crate::views::setup::setup_words::IDEA_COUNT;
use crate::views::setup::state::use_setup;

const HOME_LINK: &str =
    "motion-press flex h-14 w-full items-center justify-center rounded-lg bg-primary text-base \
    font-semibold text-primary-foreground hover:bg-primary/85";

#[component]
pub fn ShowIdeasPage(brand: Brand, children: Element) -> Element {
    let mut setup = use_setup();
    let mut version = use_signal(|| 0);
    let page = use_api(move || {
        version();
        async { fetch_json::<FittingPage>(&format!("/brand/ads?limit={IDEA_COUNT}")).await }
    });
    let found = page.read().clone();
    let title = match &found {
        Some(Ok(page)) => format_ideas_title(page.items.len()),
        _ => "Ads for your brand".to_string(),
    };
    let is_short = matches!(&found, Some(Ok(page)) if page.items.len() < IDEA_COUNT);
    rsx! {
        ShowAccountFrame {
            title,
            detail: if is_short { "Add a type of product or another country, and we look again." } else { "Brands pay for these ads day after day. Open one to see what it does." },
            actions: rsx! {
                Link { to: Route::Dashboard {}, class: HOME_LINK, "Open kilat" }
                button { r#type: "button", class: TEXT_LINK, onclick: move |_| setup.step.set(SetupStep::Check), "Change my brand" }
            },
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(page)) => rsx! {
                    for idea in page.items {
                        ShowIdeaCard { key: "{idea.ad.id}", idea, on_hide: move |()| version += 1 }
                    }
                },
            }
            {children}
        }
    }
}

#[component]
pub fn ShowIdeaCard(idea: FittingAd, on_hide: EventHandler<()>) -> Element {
    let toasts = use_toasts();
    let mut is_hiding = use_signal(|| false);
    let FittingAd { ad, reason } = idea;
    let place = use_market().find_ad_place(&ad);
    let id = ad.id.clone();
    let hide = move |_| {
        if is_hiding() {
            return;
        }
        is_hiding.set(true);
        let body = HideRequest { ad_id: id.clone() };
        spawn(async move {
            match send_quiet("/brand/hidden", &body).await {
                Ok(()) => on_hide.call(()),
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
            is_hiding.set(false);
        });
    };
    rsx! {
        article { class: "flex flex-col gap-3",
            div { class: "group relative flex flex-col gap-3 rounded-lg focus-within:ring-2 focus-within:ring-ring",
                ShowAdPreview { ad: ad.clone() }
                div { class: "flex flex-col gap-1",
                    p { class: "text-[15px] font-semibold leading-6 text-warning", "{format_reason(&reason)}" }
                    Link { to: Route::AdPage { id: ad.id.clone() }, class: "line-clamp-2 text-lg font-bold leading-7 text-foreground outline-none after:absolute after:inset-0 group-hover:underline", "{format_ad_title(&ad)}" }
                    p { class: "text-[15px] leading-6 text-muted-foreground", "{format_ad_run(&ad, &[])}" }
                    if let Some(place) = place {
                        p { class: "text-sm leading-5 text-muted-foreground", "{place}" }
                    }
                }
            }
            button { r#type: "button", class: "h-11 cursor-pointer self-start text-base font-semibold text-foreground hover:underline disabled:opacity-60", disabled: is_hiding(), onclick: hide, "Not for me" }
        }
    }
}
