use dioxus::prelude::*;

use crate::route::Route;

const BUTTON: &str = "flex h-12 min-w-0 flex-1 items-center justify-center rounded-lg border \
    border-foreground/40 px-3 text-base font-semibold text-foreground hover:bg-background";

#[component]
pub fn ShowMakeLinks(id: String, post_id: Option<String>, can_make: bool) -> Element {
    let label = if post_id.is_some() {
        "Make another"
    } else {
        "Make my version"
    };
    rsx! {
        if can_make || post_id.is_some() {
            div { class: "flex flex-wrap gap-3",
                if let Some(post_id) = post_id {
                    Link { to: Route::PostPage { id: post_id }, class: BUTTON, "See your post" }
                }
                if can_make {
                    Link { to: Route::MakeVersion { id }, class: BUTTON, "{label}" }
                }
            }
        }
    }
}
