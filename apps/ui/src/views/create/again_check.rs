use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::create::claim::ShowClaimCheck;
use crate::views::create::post_poll::use_post;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;

#[component]
pub fn ShowAgainCheck(id: ReadSignal<String>) -> Element {
    let pages = navigator();
    let version = use_signal(|| 0);
    let mut post = use_post(id, version);
    let on_change = use_callback(move |changed: Post| post.set(Some(Ok(changed))));
    let open_post = use_callback(move |()| {
        pages.replace(Route::PostPage { id: id() });
    });
    let found = post();
    let is_done = matches!(&found, Some(Ok(post)) if post.claims.is_empty());
    use_effect(use_reactive!(|is_done| {
        if is_done {
            pages.replace(Route::Places { id: id() });
        }
    }));
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            match found {
                Some(Ok(post)) if !post.claims.is_empty() => rsx! {
                    ShowClaimCheck { key: "{post.claims[0].sentence}", post, on_change, on_edit: open_post, on_close: open_post }
                },
                Some(Err(error)) => rsx! {
                    ShowBackLink { to: Route::Create {}, label: "Create" }
                    ShowErrorText { error }
                },
                _ => rsx! { ShowLoadingRows {} },
            }
        }
    }
}
