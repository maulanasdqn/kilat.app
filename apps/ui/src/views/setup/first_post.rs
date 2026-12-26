use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::brand_types::FittingPage;
use crate::api::brand_types::SetupStep;
use crate::api::client::fetch_json;
use crate::api::credit_calls::load_credits;
use crate::api::post_types::PostRequest;
use crate::api::session::use_api;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::TEXT_LINK;
use crate::views::ad_words::find_ad_image;
use crate::views::ad_words::format_ad_title;
use crate::views::ad_words::format_brand_days;
use crate::views::create::start_post;
use crate::views::create::ShowPostPicture;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::setup::search_watch::use_search_watch;
use crate::views::setup::search_watch::ShowSearchLine;
use crate::views::setup::setup_words::format_first_detail;
use crate::views::setup::setup_words::IDEA_COUNT;
use crate::views::setup::state::use_setup;
use crate::views::text_language::find_ad_language;

fn use_ad_tap(attempt: Attempt) -> Callback<String> {
    let pages = navigator();
    use_callback(move |id: String| {
        attempt.start(async move {
            let request = PostRequest {
                ad_id: Some(id.clone()),
                ..PostRequest::default()
            };
            let page = match start_post(&request).await {
                Ok(Some(post)) => Route::PostPage { id: post.id },
                Ok(None) => Route::EmptyCredits {
                    posts: 0,
                    post: String::new(),
                },
                Err(error) if error.is_invalid() => Route::MakeVersion { id },
                Err(error) => return Err(error.into()),
            };
            pages.push(page);
            Ok(())
        });
    })
}

#[component]
pub fn ShowFirstPost() -> Element {
    let mut setup = use_setup();
    let watch = use_search_watch();
    let is_searching = watch.find_running().is_some();
    let attempt = use_attempt();
    let on_tap = use_ad_tap(attempt);
    let plan = use_api(load_credits);
    let page = use_api(move || {
        watch.read_version();
        async { fetch_json::<FittingPage>(&format!("/brand/ads?limit={IDEA_COUNT}")).await }
    });
    let plan = plan.read().clone().and_then(Result::ok);
    let found = page.read().clone();
    rsx! {
        ShowAccountFrame {
            title: "Make your first post",
            detail: format_first_detail(plan.as_ref()),
            has_logo: false,
            actions: rsx! {
                Link { to: Route::Dashboard {}, class: TEXT_LINK, "Look around first" }
                button { r#type: "button", class: TEXT_LINK, onclick: move |_| setup.step.set(SetupStep::Check), "Change my brand" }
            },
            ShowProblemBox { attempt }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(page)) if page.items.is_empty() && !is_searching => rsx! { ShowMissingAds {} },
                Some(Ok(page)) => rsx! {
                    div { class: "flex flex-col gap-3",
                        for idea in page.items {
                            ShowAdCard { key: "{idea.ad.id}", ad: idea.ad, attempt, on_tap }
                        }
                    }
                },
            }
            ShowSearchLine { watch, start: "We look for ads about" }
        }
    }
}

#[component]
fn ShowMissingAds() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            p { class: "text-base leading-6 text-foreground", "We found no ad that fits yet. You can start with your own idea" }
            Link { to: Route::Create {}, class: "flex h-14 w-full items-center justify-center rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85", "Write what you want to say" }
        }
    }
}

#[component]
fn ShowAdCard(ad: Ad, attempt: Attempt, on_tap: Callback<String>) -> Element {
    let mut is_tapped = use_signal(|| false);
    let is_running = attempt.is_running();
    let icon = if is_running && is_tapped() {
        (IconName::Loader, "size-5 shrink-0 animate-spin")
    } else {
        (IconName::ChevronRight, "size-5 shrink-0")
    };
    let id = ad.id.clone();
    let start = move |_| {
        is_tapped.set(true);
        on_tap.call(id.clone());
    };
    rsx! {
        button { r#type: "button", class: "motion-press flex w-full cursor-pointer items-center gap-4 rounded-lg bg-muted p-4 text-left hover:bg-muted/70 disabled:cursor-default disabled:opacity-60", disabled: is_running, onclick: start,
            ShowPostPicture { image: find_ad_image(&ad), class: "h-20 w-18" }
            span { class: "flex min-w-0 flex-1 flex-col gap-1",
                span { class: "line-clamp-2 break-words text-lg font-bold leading-[1.5625rem] text-foreground", lang: find_ad_language(&ad), "{format_ad_title(&ad)}" }
                span { class: "text-[0.9375rem] leading-6 text-foreground/80", "{format_brand_days(&ad)}" }
            }
            ShowIcon { name: icon.0, class: icon.1 }
        }
    }
}
