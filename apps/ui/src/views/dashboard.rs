use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::SetupStep;
use crate::api::brand_types::Week;
use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::early::use_early_answers;
use crate::api::early::use_page_api;
use crate::api::session::use_session;
use crate::browser::wait_for_millis;
use crate::browser::wait_for_return;
use crate::route::Route;
use crate::views::home_hero::ShowHomeFind;
use crate::views::home_hero::ShowHomeTop;
use crate::views::home_shortcuts::ShowHomeShortcuts;
use crate::views::home_shortcuts::ShowProjectsLink;
use crate::views::home_team::ShowTeamHome;
use crate::views::home_week::ShowWeek;
use crate::views::market::BRAND_PATH;
use crate::views::phone::use_first_phone;
use crate::views::questions::ShowHomeQuestions;
use crate::views::safe_login::lost_step::ShowLostStep;
use crate::views::setup::is_setup_open;
use crate::views::setup::ShowSetupCard;
use crate::views::waiting::HomeWork;
use crate::views::waiting::ShowHomeBill;
use crate::views::waiting::ShowHomeCards;
use crate::views::waiting::ShowHomeVideo;
use crate::views::waiting::ShowHomeWaiting;

pub const WEEK_PATH: &str = "/brand/week";
const POLL_MILLIS: u32 = 4_000;
const WIDE: &str = "hidden flex-col gap-6 lg:flex";

async fn watch_week(mut week: Signal<Option<Result<Week, ApiError>>>) {
    loop {
        let found = fetch_json::<Week>(WEEK_PATH).await;
        let is_looking = matches!(&found, Ok(week) if week.is_looking);
        if found.is_ok() || week.peek().is_none() {
            week.set(Some(found));
        }
        if is_looking {
            wait_for_millis(POLL_MILLIS).await;
        } else {
            wait_for_return().await;
        }
    }
}

fn use_open_setup(step: Option<SetupStep>) {
    let session = use_session();
    let navigator = use_navigator();
    use_effect(use_reactive!(|step| {
        let is_open = step.is_some_and(is_setup_open);
        if is_open && !session.has_brands() {
            navigator.replace(Route::Welcome {});
        }
    }));
}

fn list_week_brands(found: Option<&Result<Week, ApiError>>) -> Vec<String> {
    let Some(Ok(week)) = found else {
        return Vec::new();
    };
    week.brands
        .rows
        .iter()
        .map(|row| row.brand.clone())
        .collect()
}

#[component]
pub fn ShowDashboard() -> Element {
    let session = use_session();
    let can_write = session.can_write() && !session.is_brand_waiting();
    let brand = use_page_api::<Brand>(|| BRAND_PATH.to_string());
    let (step, is_told) = match &*brand.read() {
        Some(Ok(brand)) => (Some(brand.details.step), brand.details.is_told()),
        _ => (None, false),
    };
    use_open_setup(step);
    use_first_phone(can_write && step.is_some_and(|step| !is_setup_open(step)));
    let early = use_early_answers();
    let week = use_signal(|| early.find::<Week>(WEEK_PATH).map(Ok));
    use_hook(move || spawn(watch_week(week)));
    let found = week();
    let brands = list_week_brands(found.as_ref());
    let work = use_signal(HomeWork::default);
    let has_setup = step.is_some_and(is_setup_open);
    let is_calm =
        !has_setup && (!can_write || work.read().is_calm()) && !work.read().has_other_work();
    rsx! {
        ShowHomeTop { is_large: is_calm }
        if is_calm {
            div { class: WIDE, ShowHomeFind { brands: brands.clone() } }
        }
        ShowHomeWork { step, is_told, can_write, work }
        div { class: WIDE,
            if !is_calm {
                ShowHomeFind { brands: brands.clone() }
            }
            ShowHomeShortcuts {}
        }
        ShowHomeNews { week: found, brands, can_write }
    }
}

#[component]
fn ShowHomeWork(
    step: Option<SetupStep>,
    is_told: bool,
    can_write: bool,
    work: Signal<HomeWork>,
) -> Element {
    rsx! {
        ShowHomeBill { work }
        ShowLostStep {}
        if let Some(step) = step {
            ShowSetupCard { step, is_told }
        }
        if can_write {
            ShowHomeVideo { work }
            ShowHomeWaiting { has_week: step.is_some_and(|step| !is_setup_open(step)), work }
        }
        ShowHomeCards { work }
    }
}

#[component]
fn ShowHomeNews(
    week: Option<Result<Week, ApiError>>,
    brands: Vec<String>,
    can_write: bool,
) -> Element {
    rsx! {
        div { class: "mt-4 flex flex-col gap-9",
            ShowWeek { week }
            if can_write {
                ShowHomeQuestions {}
            }
            div { class: "flex flex-col gap-6 lg:hidden",
                ShowHomeFind { brands }
                ShowHomeShortcuts {}
                ShowProjectsLink {}
            }
            if use_session().is_team() {
                ShowTeamHome {}
            }
        }
    }
}
