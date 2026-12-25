use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::own_brand_calls::load_post_part;
use crate::api::plan_calls::save_posted;
use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::account::attempt::Attempt;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::own_brands::ShowBrandLine;

pub const TITLE: &str = "text-3xl font-bold leading-10 tracking-tight text-foreground";
pub const MAIN: &str = "flex h-14 w-full cursor-pointer items-center justify-center rounded-lg \
    bg-primary px-4 text-base font-semibold text-primary-foreground hover:bg-primary/85 \
    disabled:cursor-not-allowed disabled:opacity-60";
pub const SECOND: &str =
    "flex min-h-14 w-full cursor-pointer items-center justify-center rounded-lg \
    border border-foreground/40 px-3 py-2 text-base font-semibold text-foreground hover:bg-muted \
    disabled:cursor-not-allowed disabled:opacity-60";

type LoadedPost = Signal<Option<Result<Post, ApiError>>>;

pub fn use_one_post(id: ReadSignal<String>) -> LoadedPost {
    let answer = use_api(move || {
        let path = format!("/posts/{id}");
        async move { load_post_part::<Post>((&id(), &path)).await }
    });
    let mut post = use_signal(|| None);
    use_effect(move || post.set(answer.read().clone()));
    post
}

pub fn use_posted_turn(
    (id, place): (&str, PostPlace),
    attempt: Attempt,
    on_change: EventHandler<Post>,
) -> Callback<()> {
    let id = id.to_string();
    use_callback(move |()| {
        let id = id.clone();
        attempt.start(async move {
            on_change.call(save_posted(&id, place).await?);
            Ok(())
        });
    })
}

pub fn use_waiting_exit(id: ReadSignal<String>) {
    let is_waiting = use_session().is_brand_waiting();
    let pages = use_navigator();
    use_effect(use_reactive!(|is_waiting| {
        if is_waiting {
            pages.replace(Route::PostPage { id: id() });
        }
    }));
}

#[component]
pub fn ShowPostTitle(title: String) -> Element {
    rsx! {
        ShowBrandLine {}
        h1 { class: TITLE, "{title}" }
    }
}

#[component]
pub fn ShowNoPost(error: Option<ApiError>) -> Element {
    match error {
        None => rsx! { ShowLoadingRows {} },
        Some(error) if error.is_missing() => rsx! {
            ShowBackLink { to: Route::Publish {}, label: "Publish" }
            h1 { class: TITLE, "kilat does not have this post" }
        },
        Some(error) => rsx! { ShowErrorText { error } },
    }
}
