use dioxus::prelude::*;

use crate::api::session::use_session;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::publish::MAIN;
use crate::views::results::lesson_words::MORE_CAROUSELS;

#[component]
pub fn ShowLikeButton(id: String, is_carousel: bool) -> Element {
    let session = use_session();
    if !session.can_write() || session.is_brand_waiting() {
        return rsx! {};
    }
    let label = if is_carousel {
        MORE_CAROUSELS
    } else {
        "Make another one like this"
    };
    rsx! {
        ShowActionBar {
            ShowMainPart {
                Link { to: Route::LikePost { id }, class: MAIN, "{label}" }
            }
        }
    }
}
