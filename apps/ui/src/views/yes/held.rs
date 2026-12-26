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
use crate::views::own_brands::ShowBrandLine;
use crate::views::publish::ShowTimeSheet;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;
use crate::views::yes::note::ShowOwnerNote;
use crate::views::yes::open_sheet::ShowOpenLink;
use crate::views::yes::rows::ShowMissedPost;
use crate::views::yes::wish::ShowSmallPost;
use crate::views::yes::words::format_change;
use crate::views::yes::words::format_deadline;
use crate::views::yes::words::format_owner_line;
use crate::views::yes::LINK;

const LINE: &str = "text-base leading-6 text-muted-foreground [overflow-wrap:anywhere]";

#[component]
pub fn ShowHeldPost(post: Post, on_change: EventHandler<Post>) -> Element {
    let can_say_yes = use_session().can_say_yes();
    if post.send.is_missed {
        return rsx! {
            ShowBackLink { to: Route::Publish {}, label: "Publish" }
            ShowBrandLine {}
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "This {post.get_noun()} got no yes in time" }
            ShowMissedPost { post, on_change }
        };
    }
    if post.yes_step == YesStep::Change && !can_say_yes {
        return rsx! {
            ShowBackLink { to: Route::Publish {}, label: "Publish" }
            ShowBrandLine {}
            h1 { tabindex: "-1", class: "{TITLE} outline-none [overflow-wrap:anywhere]", "{format_change(&post, false)}" }
            ShowSmallPost { post: post.clone() }
            ShowOwnerNote { post: post.clone(), on_change, has_link: true }
            ShowOpenLink { post, on_change }
        };
    }
    rsx! {
        ShowBackLink { to: Route::Publish {}, label: "Publish" }
        if can_say_yes {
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
        format!("This {} waits for your yes", post.get_noun())
    } else {
        format_change(&post, true)
    };
    let id = post.id.clone();
    let noun = post.get_noun();
    rsx! {
        div { class: "flex flex-col gap-1",
            ShowBrandLine {}
            h1 { tabindex: "-1", class: "{TITLE} outline-none [overflow-wrap:anywhere]", "{title}" }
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
                    Link { to: Route::AskedPosts {}, class: MAIN, "Read the {noun}" }
                } else {
                    Link { to: Route::PostPage { id }, class: MAIN, "Open the {noun}" }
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
    let id = post.id.clone();
    let noun = post.get_noun();
    rsx! {
        div { class: "flex flex-col gap-1",
            ShowBrandLine {}
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "Your {noun} waits for a yes" }
            p { class: "{LINE} min-h-12", role: "status",
                if week.read().is_some() && asked.read().is_some() { "{format_owner_line(&readers, has_mail)}" }
            }
        }
        ShowSmallPost { post: post.clone() }
        div { class: "flex flex-col gap-1 rounded-lg bg-muted p-4",
            h2 { class: "text-base font-semibold leading-6 text-foreground", "{format_deadline(&post)}" }
            p { class: "text-[0.9375rem] leading-6 text-foreground/80", "Then it does not go out, and you choose a new day" }
        }
        ShowHeldLinks { post, on_change }
        div { class: "flex-1" }
        ShowActionBar {
            ShowMainPart {
                if ready > 0 {
                    Link { to: Route::Review {}, class: MAIN, "Read the next post" }
                } else {
                    Link { to: Route::Create {}, class: MAIN, "Make the next post" }
                }
            }
            Link { to: Route::PostPage { id }, class: SECOND, "Change this {noun}" }
        }
    }
}

#[component]
fn ShowHeldLinks(post: Post, on_change: EventHandler<Post>) -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center justify-between gap-x-4",
            ShowOpenLink { post: post.clone(), on_change }
            ShowTimeLink { post, on_change }
        }
    }
}

#[component]
fn ShowTimeLink(post: Post, on_change: EventHandler<Post>) -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        button { r#type: "button", class: LINK, onclick: move |_| is_open.set(true), "Change the time" }
        if is_open() {
            ShowTimeSheet { post, on_change, on_close: move |()| is_open.set(false) }
        }
    }
}
