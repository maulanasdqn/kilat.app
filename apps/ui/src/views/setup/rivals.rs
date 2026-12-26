use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::BrandDetails;
use crate::api::brand_types::BrandRequest;
use crate::api::brand_types::RivalBrand;
use crate::api::brand_types::SetupStep;
use crate::api::client::fetch_json;
use crate::api::client::send_quiet;
use crate::api::client::ApiError;
use crate::api::session::use_api;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::load_state::ShowErrorText;
use crate::views::setup::rival_rows::ShowRivalChoices;
use crate::views::setup::search_watch::use_search_watch;
use crate::views::setup::search_watch::ShowSearchLine;
use crate::views::setup::setup_words::format_rivals_action;
use crate::views::setup::setup_words::MAX_RIVALS;
use crate::views::setup::state::use_setup;
use crate::views::setup::state::Setup;

const fn find_search_start(is_service: bool) -> &'static str {
    if is_service {
        "We look for ads about"
    } else {
        "We look for brands that sell"
    }
}

async fn save_rivals(names: Vec<String>) -> Result<(), ApiError> {
    for brand in names {
        send_quiet("/brands/followed", &BrandRequest { brand }).await?;
    }
    Ok(())
}

async fn save_choices(
    setup: Setup,
    chosen: Signal<Vec<String>>,
    details: Signal<BrandDetails>,
) -> Result<(), Problem> {
    save_rivals(chosen()).await?;
    setup.save_step(SetupStep::Done, details()).await?;
    Ok(())
}

#[component]
fn ShowRivalActions(attempt: Attempt, count: usize, on_skip: EventHandler<()>) -> Element {
    rsx! {
        ShowMainPart {
            ShowProblemBox { attempt }
            if count > 0 {
                ShowSubmitButton { label: format_rivals_action(count), is_running: attempt.is_running() }
            }
            button { r#type: "button", class: TEXT_LINK, disabled: attempt.is_running(), onclick: move |_| on_skip.call(()), "Not now" }
        }
    }
}

#[component]
pub fn ShowRivalsPage(brand: Brand) -> Element {
    let mut setup = use_setup();
    let attempt = use_attempt();
    let watch = use_search_watch();
    let mut chosen = use_signal(Vec::<String>::new);
    let is_service = brand.details.is_service;
    let start = find_search_start(is_service);
    let details = use_signal(|| brand.details);
    let rivals = use_api(move || {
        watch.read_version();
        async { fetch_json::<Vec<RivalBrand>>("/brand/rivals").await }
    });
    let finish = move || attempt.start(save_choices(setup, chosen, details));
    let count = chosen.read().len();
    let found = rivals.read().clone();
    let error = found.clone().and_then(Result::err);
    let rows = found.and_then(Result::ok).unwrap_or_default();
    rsx! {
        form { onsubmit: move |event: FormEvent| { event.prevent_default(); finish(); },
            ShowAccountFrame {
                title: "Who do you compete with?",
                detail: "Choose up to {MAX_RIVALS}. We show you each new ad they run.",
                on_back: move |()| setup.step.set(SetupStep::Check),
                has_bar: true,
                actions: rsx! {
                    ShowRivalActions { attempt, count, on_skip: move |()| { chosen.write().clear(); finish(); } }
                },
                if let Some(error) = error {
                    ShowErrorText { error }
                }
                ShowSearchLine { watch, start }
                ShowRivalChoices { rows, chosen, is_service }
            }
        }
    }
}
