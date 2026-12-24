use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::Week;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::layout::ShowAccountButton;
use crate::route::Route;
use crate::views::home_search::ShowHomeSearch;
use crate::views::home_team::ShowTeamHome;
use crate::views::home_week::has_news;
use crate::views::home_week::ShowWeek;
use crate::views::setup::is_setup_open;
use crate::views::setup::ShowSetupCard;

#[component]
pub fn ShowDashboard() -> Element {
    let is_team = use_session().is_team();
    let navigator = use_navigator();
    let brand = use_api(|| fetch_json::<Brand>("/brand"));
    let step = match &*brand.read() {
        Some(Ok(brand)) => Some(brand.details.step),
        _ => None,
    };
    use_effect(use_reactive!(|step| {
        if step.is_some_and(is_setup_open) {
            navigator.replace(Route::Welcome {});
        }
    }));
    let week = use_api(|| fetch_json::<Week>("/brand/week"));
    let found = week.read().clone();
    let has_news = matches!(&found, Some(Ok(week)) if has_news(week));
    let title = if has_news { "New this week" } else { "Home" };
    rsx! {
        div { class: "flex items-center justify-between",
            h1 { class: "text-[28px] font-bold leading-9 tracking-tight text-foreground", "{title}" }
            ShowAccountButton {}
        }
        if let Some(step) = step {
            ShowSetupCard { step }
        }
        ShowHomeSearch {}
        div { class: "mt-4 flex flex-col gap-9",
            ShowWeek { week: found }
            if is_team {
                ShowTeamHome {}
            }
        }
    }
}
