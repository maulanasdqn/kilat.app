use dioxus::prelude::*;

use crate::ui::long_press::ShowLongPress;

use crate::api::blog_calls::delete_blog;
use crate::api::blog_calls::load_blog;
use crate::api::blog_calls::BlogSite;
use crate::api::session::use_api;
use crate::route::Route;
use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::ui::card::ShowCard;
use crate::ui::card::ShowCardContent;
use crate::ui::card::ShowCardHeader;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::format::format_noun_count;

const LINK: &str = "inline-flex min-h-11 items-center text-base font-semibold text-foreground \
    hover:underline";

fn format_end(site: &BlogSite) -> String {
    match site.planned_count {
        0 => "kilat deletes the login. You can connect again later".to_string(),
        count => {
            let posts = format_noun_count(count, "planned post");
            format!("kilat deletes the login. You post your {posts} by hand")
        }
    }
}

#[component]
pub fn ShowBlogCard() -> Element {
    let mut answer = use_api(load_blog);
    let site = answer.read().as_ref().and_then(|site| site.clone().ok());
    let Some(site) = site.filter(|site| site.is_open) else {
        return rsx! {};
    };
    let place = Route::ConnectBlog {
        post: String::new(),
    };
    rsx! {
        ShowCard {
            ShowCardHeader {
                div { class: "flex items-center gap-2",
                    div { class: "text-muted-foreground", ShowIcon { name: IconName::Globe } }
                    h2 { class: "font-semibold", "WordPress" }
                }
            }
            ShowCardContent { class: "space-y-2",
                match site.name.clone() {
                    None => rsx! {
                        p { class: "text-sm text-muted-foreground", "kilat posts to your blog at the time that you choose" }
                        Link { to: place, class: LINK, "Connect WordPress" }
                    },
                    Some(name) => rsx! {
                        p { class: "break-all text-base font-medium text-foreground", "{name}" }
                        if site.is_lost {
                            p { class: "text-sm text-warning", "WordPress asks you to log in again" }
                            Link { to: place, class: LINK, "Log in to WordPress" }
                        } else {
                            p { class: "text-sm text-muted-foreground", "Your posts for WordPress go out by themselves" }
                        }
                        ShowDisconnect { site, on_change: move |()| answer.restart() }
                    },
                }
            }
        }
    }
}

#[component]
fn ShowDisconnect(site: BlogSite, on_change: EventHandler<()>) -> Element {
    let mut is_open = use_signal(|| false);
    let attempt = use_attempt();
    let remove = move |()| {
        attempt.start(async move {
            delete_blog().await?;
            on_change.call(());
            Ok(())
        });
    };
    if !is_open() {
        return rsx! {
            button { r#type: "button", class: "{LINK} w-full cursor-pointer", onclick: move |_| is_open.set(true), "Disconnect" }
        };
    }
    rsx! {
        p { role: "status", class: "text-sm text-foreground", "{format_end(&site)}" }
        ShowProblemBox { attempt }
        div { class: "flex flex-wrap gap-2",
            ShowLongPress { label: "Disconnect", class: "inline-flex h-10 items-center justify-center rounded-md bg-primary px-4 text-sm font-medium text-primary-foreground hover:bg-primary/85 disabled:opacity-50", disabled: attempt.is_running(), on_done: remove }
            ShowButton { variant: ButtonVariant::Outline, onclick: move |_| is_open.set(false), "Stay connected" }
        }
    }
}
