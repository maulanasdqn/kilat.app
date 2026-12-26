use dioxus::prelude::*;

use crate::api::ask_types::load_ask;
use crate::api::ask_types::load_asked_idea;
use crate::api::ask_types::send_ask;
use crate::api::ask_types::AskView;
use crate::api::ask_types::AskWay;
use crate::api::client::ApiError;
use crate::api::post_types::Allowance;
use crate::api::post_types::CreditLine;
use crate::api::post_types::PostRequest;
use crate::api::post_types::WriteStop;
use crate::api::session::use_api;
use crate::api::word_store::build_draft_key;
use crate::api::word_store::save_words;
use crate::api::word_store::StoredDraft;
use crate::browser::copy_to_clipboard;
use crate::browser_media::send_shared_files;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::build_start_route;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ASK_OWNER;
use crate::views::plan::ask_words::build_ask_message;
use crate::views::plan::ask_words::format_ask_line;
use crate::views::plan::ask_words::format_asked_line;
use crate::views::plan::ask_words::format_stay_line;
use crate::views::plan::BUTTON;
use crate::views::plan::OUTLINE;

const COPIED: &str = "The message is copied";

pub type FoundIdea = Result<PostRequest, Problem>;

pub fn find_owner_stop(allowance: Option<&Allowance>, is_owner: bool) -> Option<CreditLine> {
    let credits = allowance.and_then(|allowance| allowance.credits.clone());
    credits.filter(|credits| !is_owner && credits.stop == Some(WriteStop::Credits))
}

#[component]
pub fn ShowAskCard(credits: CreditLine, on_read: Callback<(), FoundIdea>) -> Element {
    let answer = use_api(load_ask);
    let found = answer.read().clone();
    let owner = found.as_ref().and_then(|found| found.as_ref().ok());
    let line = format_ask_line(&credits, owner.and_then(|view| view.owner_email.as_deref()));
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-xl font-bold leading-7 text-foreground", "Ask the owner for a plan to write this post" }
                p { class: "break-words text-base leading-6 text-foreground/80", "{line}" }
            }
            ShowAskWays { found, on_read }
        }
    }
}

#[component]
pub fn ShowAskButtons(#[props(default)] posts: usize) -> Element {
    let answer = use_api(load_ask);
    let found = answer.read().clone();
    rsx! { ShowAskWays { found, posts } }
}

#[component]
fn ShowAskWays(
    found: Option<Result<AskView, ApiError>>,
    on_read: Option<Callback<(), FoundIdea>>,
    #[props(default)] posts: usize,
) -> Element {
    match found {
        None => rsx! { div { class: "skeleton h-14 rounded-lg" } },
        Some(Err(_)) => rsx! {
            p { class: "text-base font-semibold leading-6 text-foreground", "{ASK_OWNER}" }
        },
        Some(Ok(view)) => rsx! { ShowOpenWays { first: view, on_read, posts } },
    }
}

const fn build_email_label(on_read: Option<Callback<(), FoundIdea>>) -> &'static str {
    if on_read.is_some() {
        "Email my idea to the owner"
    } else {
        "Email the owner"
    }
}

#[component]
fn ShowOpenWays(first: AskView, on_read: Option<Callback<(), FoundIdea>>, posts: usize) -> Element {
    let mut view = use_signal(|| first);
    let (attempt, toasts) = (use_attempt(), use_toasts());
    let read = move || on_read.map_or_else(|| Ok(PostRequest::default()), |read| read.call(()));
    let send_email = move |_| {
        attempt.start(async move {
            view.set(send_ask((AskWay::Email, posts), &read()?).await?);
            Ok(())
        });
    };
    let send_link = move |_| {
        attempt.start(async move {
            let request = read()?;
            let text = build_ask_message(Some(&request), &view.peek().plans_link);
            copy_to_clipboard(&text);
            if send_shared_files(&text, &[]).await.is_empty() {
                toasts.show(IconName::Check, COPIED);
            }
            view.set(send_ask((AskWay::Link, posts), &request).await?);
            Ok(())
        });
    };
    let label = build_email_label(on_read);
    let (shown, is_running) = (view(), attempt.is_running());
    let asked = format_asked_line(&shown).unwrap_or_default();
    let has_asked = !asked.is_empty();
    rsx! {
        ShowProblemBox { attempt }
        p { role: "status", class: "text-base font-semibold leading-6 text-foreground empty:hidden", "{asked}" }
        div { class: "flex flex-col gap-3",
            if shown.can_email && !has_asked {
                button { r#type: "button", class: BUTTON, disabled: is_running, onclick: send_email, "{label}" }
            }
            button { r#type: "button", class: OUTLINE, disabled: is_running, onclick: send_link, "Send a link in a message" }
        }
        if let Some(line) = format_stay_line(&shown, on_read.is_some()).filter(|_| posts == 0) {
            p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{line}" }
        }
    }
}

fn build_idea_route(request: &PostRequest) -> Route {
    if let Some(id) = request.like_id.clone() {
        return Route::LikePost { id };
    }
    if let Some(id) = request.ad_id.clone() {
        return Route::MakeVersion { id };
    }
    build_start_route(request.opening)
}

#[component]
pub fn ShowAskedIdea() -> Element {
    let pages = navigator();
    let answer = use_api(move || async move {
        let request = load_asked_idea().await?;
        let key = build_draft_key(&request);
        let page = build_idea_route(&request);
        let post_id = None;
        save_words(&key, &StoredDraft { request, post_id });
        pages.replace(page);
        Ok(())
    });
    let found = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "Create" }
            if let Some(Err(error)) = found {
                ShowErrorText { error }
                Link { to: Route::Create {}, class: BUTTON, "Write a new idea" }
            } else {
                div { class: "skeleton h-28 rounded-lg" }
                div { class: "skeleton h-18 rounded-lg" }
            }
        }
    }
}
