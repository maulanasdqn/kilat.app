use dioxus::prelude::*;

use crate::api::post_calls::start_change;
use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::api::write_kind::WriteKind;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::carousel::ShowCarouselPage;
use crate::views::create::article::format_article_label;
use crate::views::create::article::ShowArticlePage;
use crate::views::create::article::ShowWaitForm;
use crate::views::create::claim_step::ShowClaimStep;
use crate::views::create::delete::ShowDeletePost;
use crate::views::create::focus::use_end_focus;
use crate::views::create::missing_product::ShowMissingProduct;
use crate::views::create::moved_post::ShowMovedPost;
use crate::views::create::post_poll::use_post;
use crate::views::create::post_poll::LoadedPost;
use crate::views::create::post_ready::ShowReadyPost;
use crate::views::create::post_words::format_kind_label;
use crate::views::create::post_words::format_no_cost;
use crate::views::create::start::use_allowance;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;

const TITLE: &str = "text-2xl font-bold leading-8 tracking-tight text-foreground";

#[component]
pub fn ShowPostPage(id: ReadSignal<String>) -> Element {
    let mut version = use_signal(|| 0);
    let mut post = use_post(id, version);
    let mut is_checking = use_signal(|| false);
    let mut is_open = use_signal(|| false);
    let on_change = use_callback(move |changed: Post| {
        if changed.claims.is_empty() {
            is_checking.set(false);
        }
        if changed.is_writing() {
            version += 1;
        }
        post.set(Some(Ok(changed)));
    });
    let found = post();
    use_end_focus(matches!(&found, Some(Ok(post)) if post.is_first_write()));
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6 has-[.wide-post]:lg:max-w-5xl",
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! { ShowMissingPost {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(post)) if post.is_fixed() => rsx! {
                    ShowMovedPost { post }
                },
                Some(Ok(post)) if post.words.is_empty() => rsx! {
                    ShowEmptyPost { post, on_change }
                },
                Some(Ok(post)) if is_checking() && !post.claims.is_empty() => rsx! {
                    ShowClaimStep { key: "{post.claims[0].sentence}", post, on_change, on_edit: move |()| { is_checking.set(false); is_open.set(true); }, on_close: move |()| is_checking.set(false) }
                },
                Some(Ok(ready)) => rsx! {
                    ShowDonePost { post: ready, loaded: post, is_open, on_change, on_check: move |()| is_checking.set(true) }
                },
            }
        }
    }
}

#[component]
fn ShowMissingPost() -> Element {
    rsx! {
        ShowBackLink { to: Route::Create {}, label: "Create" }
        h1 { class: TITLE, "kilat does not have this post" }
    }
}

#[component]
fn ShowDonePost(
    post: Post,
    loaded: LoadedPost,
    is_open: Signal<bool>,
    on_change: EventHandler<Post>,
    on_check: EventHandler<()>,
) -> Element {
    if post.is_article() {
        return rsx! {
            ShowArticlePage { key: "{post.id}", post, is_open, on_change, on_check }
        };
    }
    if post.find_carousel().is_some() {
        return rsx! {
            ShowCarouselPage { key: "{post.id}", post, loaded, is_open, on_change, on_check }
        };
    }
    rsx! {
        ShowReadyPost { key: "{post.id}", post, is_open, on_change, on_check }
    }
}

#[component]
fn ShowEmptyPost(post: Post, on_change: EventHandler<Post>) -> Element {
    let page = match (post.state, post.product.title.is_empty()) {
        (PostState::Writing, is_reading) => {
            rsx! { ShowWriting { is_reading, kind: post.get_write_kind() } }
        }
        (_, true) => rsx! { ShowMissingProduct { post, on_change } },
        _ => rsx! { ShowFailedPost { post, on_change } },
    };
    rsx! {
        ShowBackLink { to: Route::Create {}, label: "Create" }
        {page}
    }
}

#[component]
fn ShowWriting(is_reading: bool, kind: WriteKind) -> Element {
    let (work, verb) = (kind.get_noun(), kind.get_verb());
    let title = if is_reading {
        format!("kilat reads your products, then it {verb} your {work}")
    } else {
        format!("kilat {verb} your {work}")
    };
    rsx! {
        div { role: "status", class: "flex flex-col gap-2",
            h1 { class: TITLE, "{title}" }
            p { class: "text-base leading-6 text-muted-foreground", "This can take a minute. You can leave this page, and your {work} waits in Create" }
        }
        if kind == WriteKind::Article {
            ShowWaitForm {}
        } else {
            ShowLoadingRows {}
        }
    }
}

#[component]
fn ShowFailedPost(post: Post, on_change: EventHandler<Post>) -> Element {
    let attempt = use_attempt();
    let allowance = use_allowance();
    let kind = post.get_write_kind();
    let is_sold_out = post.product.is_sold_out;
    let action = if is_sold_out {
        "Write about it anyway"
    } else {
        "Try again"
    };
    let label = if kind == WriteKind::Article {
        format_article_label(action, allowance.as_ref())
    } else {
        format_kind_label(action, (allowance.as_ref(), kind))
    };
    let other = if is_sold_out {
        "Choose another product"
    } else {
        "Start with something else"
    };
    let noun = kind.get_noun();
    let cost = format_no_cost(allowance.as_ref(), kind);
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
            p { class: "text-base leading-6 text-foreground", "{cost}" }
        }
        ShowProblemBox { attempt }
        button { r#type: "button", class: "h-14 w-full cursor-pointer rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85 disabled:opacity-60", disabled: attempt.is_running(), onclick: retry, "{label}" }
        Link { to: Route::Create {}, class: TEXT_LINK, "{other}" }
        ShowDeletePost { id: post.id.clone(), noun }
    }
}
