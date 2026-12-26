use dioxus::prelude::*;

use crate::api::session::use_session;
use crate::route::Route;
use crate::views::ShowMissingPage;

#[component]
pub fn ShowTeamLayout() -> Element {
    let route = use_route::<Route>();
    if use_session().is_team() {
        return rsx! { Outlet::<Route> {} };
    }
    let address = route.to_string();
    let segments = vec![address.trim_start_matches('/').to_string()];
    rsx! { ShowMissingPage { segments } }
}
