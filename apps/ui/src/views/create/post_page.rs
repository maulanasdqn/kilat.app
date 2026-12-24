use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::post_calls::start_change;
use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::browser::wait_for_millis;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::claim::ShowClaimCheck;
use crate::views::create::delete::ShowDeletePost;
use crate::views::create::post_ready::ShowReadyPost;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;

const POLL_MILLIS: u32 = 1_500;
const TITLE: &str = "text-2xl font-bold leading-8 tracking-tight text-foreground";

type LoadedPost = Signal<Option<Result<Post, ApiError>>>;

fn use_post(id: ReadSignal<String>, version: Signal<i32>) -> LoadedPost {
    let mut post = use_signal(|| None);
    use_resource(move || {
        version();
        let path = format!("/posts/{id}");
        async move {
            loop {
                let found = fetch_json::<Post>(&path).await;
                let is_writing = matches!(&found, Ok(post) if post.state == PostState::Writing);
                post.set(Some(found));
                if !is_writing {
                    return;
                }
                wait_for_millis(POLL_MILLIS).await;
            }
        }
    });
    post
}

#[component]
pub fn ShowPostPage(id: ReadSignal<String>) -> Element {
    let mut version = use_signal(|| 0);
    let mut post = use_post(id, version);
    let mut is_checking = use_signal(|| false);
    let mut is_open = use_signal(|| false);
    let on_change = use_callback(move |changed: Post| {
        let is_writing = changed.state == PostState::Writing;
        if changed.claims.is_empty() {
            is_checking.set(false);
        }
        post.set(Some(Ok(changed)));
        if is_writing {
            version += 1;
        }
    });
    let found = post();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! {
                    ShowBackLink { to: Route::Create {}, label: "Create" }
                    h1 { class: TITLE, "kilat does not have this post" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(post)) if post.words.is_empty() => rsx! {
                    ShowBackLink { to: Route::Create {}, label: "Create" }
                    if post.state == PostState::Writing { ShowWriting {} } else { ShowFailedPost { post, on_change } }
                },
                Some(Ok(post)) if is_checking() && !post.claims.is_empty() => rsx! {
                    ShowClaimCheck { key: "{post.claims[0].sentence}", post, on_change, on_edit: move |()| { is_checking.set(false); is_open.set(true); }, on_close: move |()| is_checking.set(false) }
                },
                Some(Ok(post)) => rsx! {
                    ShowReadyPost { key: "{post.id}", post, is_open, on_change, on_check: move |()| is_checking.set(true) }
                },
            }
        }
    }
}

#[component]
fn ShowWriting() -> Element {
    rsx! {
        div { role: "status", class: "flex flex-col gap-2",
            h1 { class: TITLE, "kilat writes your post" }
            p { class: "text-base leading-6 text-muted-foreground", "This can take a minute. You can leave this page, and your post waits in Create" }
        }
        ShowLoadingRows {}
    }
}

#[component]
fn ShowFailedPost(post: Post, on_change: EventHandler<Post>) -> Element {
    let attempt = use_attempt();
    let id = post.id.clone();
    let problem = post.problem.clone().unwrap_or_default();
    let retry = move |_| {
        let id = id.clone();
        attempt.start(async move {
            on_change.call(start_change(&id, (PostChange::Again, None)).await?);
            Ok(())
        });
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { class: TITLE, "{post.product.title}" }
            p { role: "alert", class: "text-base leading-6 text-muted-foreground", "{problem}" }
        }
        ShowProblemBox { attempt }
        button { r#type: "button", class: "h-14 w-full cursor-pointer rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85 disabled:opacity-60", disabled: attempt.is_running(), onclick: retry, "Try again" }
        Link { to: Route::Create {}, class: TEXT_LINK, "Start with something else" }
        ShowDeletePost { id: post.id.clone() }
    }
}
