use dioxus::prelude::*;

use crate::api::session::use_session;
use crate::route::Route;
use crate::ui::card::Card;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::IconName;

#[component]
pub fn TeamLayout() -> Element {
    if use_session().is_team() {
        return rsx! { Outlet::<Route> {} };
    }
    rsx! {
        Card {
            EmptyState { icon: IconName::Key, title: "This page is for the kilat team", description: "Use the menu to go back to your work." }
        }
    }
}
