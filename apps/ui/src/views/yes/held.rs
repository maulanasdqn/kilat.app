use dioxus::prelude::*;

use crate::api::plan_calls::load_plan_week;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::yes_calls::load_asked;
use crate::api::yes_calls::YesStep;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::frame::TEXT_LINK;
use crate::views::own_brands::ShowBrandLine;
use crate::views::publish::ShowTimeSheet;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;
use crate::views::yes::note::ShowOwnerNote;
use crate::views::yes::rows::ShowMissedPost;
use crate::views::yes::wish::ShowSmallPost;
use crate::views::yes::words::format_change;
use crate::views::yes::words::format_deadline;
use crate::views::yes::words::format_owner_line;

const LINE: &str = "text-base leading-6 text-muted-foreground [overflow-wrap:anywhere]";

#[component]
pub fn ShowHeldPost(post: Post, on_change: EventHandler<Post>) -> Element {
    let is_owner = use_session().is_owner();
    if post.send.is_missed {
        return rsx! {
            ShowBackLink { to: Route::Publish {}, label: "Publish" }
            ShowBrandLine {}
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "This post got no yes in time" }
            ShowMissedPost { post, on_change }
        };
    }
    if post.yes_step == YesStep::Change && !is_owner {
        return rsx! {
            ShowBackLink { to: Route::Publish {}, label: "Publish" }
            ShowBrandLine {}
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "{format_change(&post, false)}" }
            ShowSmallPost { post: post.clone() }
            ShowOwnerNote { post, on_change, has_link: true }
        };
    }
    rsx! {
        ShowBackLink { to: Route::Publish {}, label: "Publish" }
        if is_owner {
            ShowOwnerPart { post, on_change }
        } else {
            ShowEditorPart { post, on_change }
        }
    }
}

#[component]
fn ShowOwnerPart(post: Post, on_change: EventHandler<Post>) -> Element {
    let is_asked = post.yes_step == YesStep::Waits;
    let title = if is_asked {
        "This post waits for your yes".to_string()
    } else {
        format_change(&post, true)
    };
    let id = post.id.clone();
    rsx! {
        div { class: "flex flex-col gap-1",
            ShowBrandLine {}
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "{title}" }
            if let Some(wish) = post.find_wish() {
                p { class: LINE, "“{wish}”" }
            }
        }
        ShowSmallPost { post: post.clone() }
        ShowTimeLink { post, on_change }
        div { class: "flex-1" }
        ShowActionBar {
            ShowMainPart {
                if is_asked {
                    Link { to: Route::AskedPosts {}, class: MAIN, "Read the post" }
                } else {
                    Link { to: Route::PostPage { id }, class: MAIN, "Open the post" }
                }
            }
        }
    }
}

#[component]
fn ShowEditorPart(post: Post, on_change: EventHandler<Post>) -> Element {
    let week = use_api(|| load_plan_week(0));
    let asked = use_api(load_asked);
    let readers = match &*asked.read() {
        Some(Ok(found)) => found.list_readers(),
        _ => Vec::new(),
    };
    let (ready, has_mail) = match &*week.read() {
        Some(Ok(week)) => (week.ready.len(), week.can_remind),
        _ => (0, false),
    };
    let has_answer = week.read().is_some() && asked.read().is_some();
    let id = post.id.clone();
    rsx! {
        div { class: "flex flex-col gap-1",
            ShowBrandLine {}
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "Your post waits for a yes" }
            p { class: "{LINE} min-h-12", role: "status",
                if has_answer { "{format_owner_line(&readers, has_mail)}" }
            }
        }
        ShowSmallPost { post: post.clone() }
        div { class: "flex flex-col gap-1 rounded-lg bg-muted p-4",
            h2 { class: "text-base font-semibold leading-6 text-foreground", "{format_deadline(&post)}" }
            p { class: "text-[0.9375rem] leading-6 text-foreground/80", "Then it does not go out, and you choose a new day" }
        }
        ShowTimeLink { post, on_change }
        div { class: "flex-1" }
        ShowActionBar {
            ShowMainPart {
                if ready > 0 {
                    Link { to: Route::Review {}, class: MAIN, "Read the next post" }
                } else {
                    Link { to: Route::Create {}, class: MAIN, "Make the next post" }
                }
            }
            Link { to: Route::PostPage { id }, class: SECOND, "Change this post" }
        }
    }
}

#[component]
fn ShowTimeLink(post: Post, on_change: EventHandler<Post>) -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        button { r#type: "button", class: "{TEXT_LINK} w-fit", onclick: move |_| is_open.set(true), "Change the time" }
        if is_open() {
            ShowTimeSheet { post, on_change, on_close: move |()| is_open.set(false) }
        }
    }
}
