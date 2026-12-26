use dioxus::prelude::*;

use crate::api::plan_calls::save_places;
use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::start_post_change;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::yes::words::format_change;
use crate::views::yes::words::ASK_LABEL;

#[component]
pub fn ShowOwnerNote(
    post: Post,
    on_change: EventHandler<Post>,
    #[props(default)] has_link: bool,
) -> Element {
    let attempt = use_attempt();
    let is_owner = use_session().is_owner();
    let must_get_yes = use_session().must_get_yes();
    let is_own = is_owner && post.find_guest().is_none();
    let Some(wish) = post.find_wish().filter(|_| !is_own) else {
        return rsx! {};
    };
    let id = post.id.clone();
    let wanted = (PostChange::Wish, Some(wish.clone()));
    let can_change = post.changes_left > 0 && post.moved.is_none() && !post.is_article();
    let is_busy = attempt.is_running() || post.state == PostState::Writing;
    let change = move |_| start_post_change((attempt, on_change), &id, wanted.clone());
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg bg-muted p-4", aria_label: "The change that you make",
            ShowWishWords { post: post.clone(), wish, has_link, is_owner }
            ShowProblemBox { attempt }
            div { class: "flex flex-col gap-3",
                if has_link {
                    Link { to: Route::PostPage { id: post.id.clone() }, class: MAIN, "Change this {post.get_noun()}" }
                } else if can_change {
                    button { r#type: "button", class: MAIN, disabled: is_busy, onclick: change, "Let kilat change it" }
                }
                if must_get_yes {
                    ShowAskAgain { post, attempt, is_busy, on_change }
                }
            }
        }
    }
}

#[component]
fn ShowWishWords(post: Post, wish: String, has_link: bool, is_owner: bool) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            if !has_link {
                h2 { class: "text-base font-semibold leading-6 text-foreground", "{format_change(&post, is_owner)}" }
            }
            p { class: "whitespace-pre-line text-lg leading-7 text-foreground [overflow-wrap:anywhere]", "“{wish}”" }
            if post.is_article() && !has_link {
                p { class: "pt-2 text-base leading-6 text-muted-foreground",
                    span { class: "lg:hidden", "Tap the part that you want to change" }
                    span { class: "hidden lg:inline", "Click the part that you want to change" }
                }
            }
        }
    }
}

#[component]
fn ShowAskAgain(
    post: Post,
    attempt: Attempt,
    is_busy: bool,
    on_change: EventHandler<Post>,
) -> Element {
    let ask = move |_| {
        let post = post.clone();
        attempt.start(async move {
            let places = post.plan.map(|plan| plan.places).unwrap_or_default();
            on_change.call(save_places(&post.id, &places).await?);
            Ok(())
        });
    };
    rsx! {
        button { r#type: "button", class: SECOND, disabled: is_busy, onclick: ask, "{ASK_LABEL} with no change" }
    }
}
