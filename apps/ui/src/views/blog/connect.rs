use dioxus::prelude::*;

use crate::api::blog_calls::load_blog;
use crate::api::blog_calls::start_blog;
use crate::api::blog_calls::BlogSite;
use crate::api::session::use_api;
use crate::browser::open_address;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowTextField;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::blog::find_page_after;
use crate::views::blog::password_form::ShowPasswordForm;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::TITLE;

const NEXT: &str = "WordPress opens and asks if kilat can post for you. Tap yes there, and you \
    come back here. We never see your own password";
const CHOICE: &str = "min-h-11 cursor-pointer text-left text-base font-semibold text-foreground \
    hover:underline";
const DETAIL: &str = "text-[0.9375rem] leading-6 text-muted-foreground";
const CLOSED_PAGE: &str = "This site does not show that page. Use an app password";

#[component]
pub fn ShowConnectBlog(post: String) -> Element {
    let answer = use_api(load_blog);
    let (back, label) = if post.is_empty() {
        (Route::Settings {}, "Settings")
    } else {
        (Route::Places { id: post.clone() }, "Where to post")
    };
    let answer = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to: back, label }
            h1 { class: TITLE, "Connect WordPress" }
            match answer {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(site)) if !site.is_open => rsx! {
                    p { class: "text-base leading-6 text-muted-foreground", "You cannot connect WordPress yet. Post by hand for now" }
                },
                Some(Ok(site)) => rsx! { ShowConnectForm { post, site } },
            }
        }
    }
}

#[component]
fn ShowConnectForm(post: String, site: BlogSite) -> Element {
    let first = use_hook(|| site.name.or(site.brand_site).unwrap_or_default());
    let address = use_signal(|| first);
    let mut has_form = use_signal(|| false);
    let mut is_closed = use_signal(|| false);
    let attempt = use_attempt();
    let after = post.clone();
    let start = move |event: FormEvent| {
        event.prevent_default();
        let post = Some(after.clone()).filter(|post| !post.is_empty());
        attempt.start(async move {
            let page = start_blog(&address(), post.as_deref()).await?;
            is_closed.set(page.approve_page.is_none());
            has_form.set(page.approve_page.is_none());
            if let Some(page) = page.approve_page {
                open_address(&page);
            }
            Ok(())
        });
    };
    if has_form() {
        return rsx! {
            if is_closed() {
                p { role: "status", class: "text-base leading-6 text-warning", "{CLOSED_PAGE}" }
            }
            ShowPasswordForm { address, post, on_back: move |()| has_form.set(false) }
        };
    }
    rsx! {
        form { class: "flex flex-col gap-4", onsubmit: start,
            ShowTextField { id: "address", label: "Address of your site", value: address, placeholder: "northbeam.example", input_mode: "url" }
            ShowProblemBox { attempt }
            ShowSubmitButton { label: "Continue to WordPress", is_running: attempt.is_running() }
            p { class: DETAIL, "{NEXT}" }
        }
        ShowOtherWays { post, on_password: move |()| has_form.set(true) }
    }
}

#[component]
fn ShowOtherWays(post: String, on_password: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex flex-col border-t border-border pt-3",
            button { r#type: "button", class: CHOICE, onclick: move |_| on_password.call(()), "Connect with an app password" }
            p { class: DETAIL, "For a site that has the page above switched off" }
        }
        if !post.is_empty() {
            div { class: "flex flex-col border-t border-border pt-3",
                Link { to: find_page_after(&post), class: "{CHOICE} inline-flex items-center", "Post by hand for now" }
                p { class: DETAIL, "You get the finished text to copy. You can connect later" }
            }
        }
    }
}
