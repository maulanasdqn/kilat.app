#[path = "idea_questions.rs"]
mod idea_questions;

use dioxus::prelude::*;

use idea_questions::ShowIdeaQuestions;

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
use crate::views::bookmark_drafts::build_ad_bookmark;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::use_market;
use crate::views::save_menu::SaveLook;
use crate::views::save_menu::ShowSaveButton;
use crate::views::setup::search_watch::use_search_watch;
use crate::views::setup::search_watch::ShowSearchLine;
use crate::views::setup::setup_words::format_ideas_title;
use crate::views::setup::setup_words::format_reason;
use crate::views::setup::setup_words::IDEA_COUNT;
use crate::views::setup::state::use_setup;
use crate::views::text_language::find_ad_language;

const HOME_LINK: &str =
    "motion-press flex h-14 w-full items-center justify-center rounded-lg border border-border \
    text-base font-semibold text-foreground hover:bg-muted";

fn find_ideas_detail(is_short: bool, is_searching: bool) -> &'static str {
    match (is_short, is_searching) {
        (true, true) => "Each ad comes here when we find it.",
        (true, false) => "Add a type of product or another country, and we look again.",
        _ => "Brands pay for these ads day after day. Save one, or open it to see what it does.",
    }
}

#[component]
pub fn ShowIdeasPage(brand: Brand, children: Element) -> Element {
    let mut setup = use_setup();
    let watch = use_search_watch();
    let is_searching = watch.find_running().is_some();
    let mut version = use_signal(|| 0);
    let page = use_api(move || {
        version();
        watch.read_version();
        async { fetch_json::<FittingPage>(&format!("/brand/ads?limit={IDEA_COUNT}")).await }
    });
    let found = page.read().clone();
    let is_short = matches!(&found, Some(Ok(page)) if page.items.len() < IDEA_COUNT);
    let title = match &found {
        Some(Ok(page)) if !(is_searching && is_short) => format_ideas_title(page.items.len()),
        _ => "Ads for your brand".to_string(),
    };
    rsx! {
        ShowAccountFrame {
            title,
            detail: find_ideas_detail(is_short, is_searching),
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
            ShowSearchLine { watch, start: "We look for ads about" }
            ShowIdeaQuestions { is_short }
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
                div { class: "overflow-hidden rounded-lg", ShowAdPreview { ad: ad.clone() } }
                div { class: "flex flex-col gap-1",
                    p { class: "text-[0.9375rem] font-semibold leading-6 text-warning", "{format_reason(&reason)}" }
                    Link { to: Route::AdPage { id: ad.id.clone() }, class: "line-clamp-2 text-lg font-bold leading-7 text-foreground outline-none after:absolute after:inset-0 group-hover:underline", lang: find_ad_language(&ad), "{format_ad_title(&ad)}" }
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{format_ad_run(&ad, &[])}" }
                    if let Some(place) = place {
                        p { class: "text-sm leading-5 text-muted-foreground", "{place}" }
                    }
                }
            }
            ShowSaveButton { draft: build_ad_bookmark(&ad), look: SaveLook::Main }
            button { r#type: "button", class: "h-11 cursor-pointer self-center px-4 text-base font-semibold text-foreground hover:underline disabled:opacity-60", disabled: is_hiding(), onclick: hide, "Not for me" }
        }
    }
}
