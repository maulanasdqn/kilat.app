use dioxus::prelude::*;

use crate::route::Route;
use crate::views::account::log_in::ShowLogInForm;

pub fn is_own_post(route: &Route) -> bool {
    matches!(
        route,
        Route::PostPage { .. }
            | Route::AgainCheck { .. }
            | Route::VideoPage { .. }
            | Route::VideoFilePage { .. }
            | Route::PhonePost { .. }
            | Route::Places { .. }
            | Route::Planned { .. }
    )
}

#[component]
pub fn ShowPostDoor() -> Element {
    rsx! {
        ShowLogInForm {
            title: "Log in to see your post",
            detail: "Your post opens after that.",
            on_done: |()| {},
        }
    }
}

#[cfg(test)]
#[path = "post_door_tests.rs"]
mod tests;
