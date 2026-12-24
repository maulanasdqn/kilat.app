use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;

pub const TITLE: &str = "text-3xl font-bold leading-10 tracking-tight text-foreground";
pub const MAIN: &str = "flex h-14 w-full cursor-pointer items-center justify-center rounded-lg \
    bg-primary px-4 text-base font-semibold text-primary-foreground hover:bg-primary/85 \
    disabled:cursor-not-allowed disabled:opacity-60";
pub const SECOND: &str =
    "flex min-h-14 w-full cursor-pointer items-center justify-center rounded-lg \
    border border-foreground/40 px-3 py-2 text-base font-semibold text-foreground hover:bg-muted \
    disabled:cursor-not-allowed disabled:opacity-60";
pub const ACTIONS: &str = "sticky bottom-0 z-20 -mx-4 flex flex-col gap-3 border-t border-border \
    bg-background px-4 pb-3 pt-4 sm:mx-0 sm:px-0";

type LoadedPost = Signal<Option<Result<Post, ApiError>>>;

pub fn use_one_post(id: ReadSignal<String>) -> LoadedPost {
    let answer = use_api(move || {
        let path = format!("/posts/{id}");
        async move { fetch_json::<Post>(&path).await }
    });
    let mut post = use_signal(|| None);
    use_effect(move || post.set(answer.read().clone()));
    post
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
