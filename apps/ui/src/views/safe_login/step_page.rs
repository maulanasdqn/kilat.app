use dioxus::prelude::*;

use crate::api::safe_login::load_second_step;
use crate::api::safe_login::SecondStep;
use crate::api::safe_login::StepKey;
use crate::api::session::use_api;
use crate::browser::move_to_title;
use crate::browser::scroll_main_to_top;
use crate::browser::wait_for_millis;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::TITLE;
use crate::views::safe_login::setup::ShowNewKey;
use crate::views::safe_login::setup::ShowSetup;
use crate::views::safe_login::spare_codes::ShowSpareCodes;
use crate::views::safe_login::step_on::ShowStepOn;

const PAGE: &str = "mx-auto flex min-h-full w-full max-w-4xl flex-col gap-6";
const RENDER_MILLIS: u32 = 80;
const SHEET_MILLIS: u32 = 250;

fn show_top() {
    spawn(async move {
        wait_for_millis(RENDER_MILLIS).await;
        scroll_main_to_top();
        move_to_title();
    });
}

#[component]
pub fn ShowSecondStep() -> Element {
    let pages = use_navigator();
    let answer = use_api(load_second_step);
    let mut codes = use_signal(Vec::new);
    let leave = move |()| {
        pages.replace(Route::OwnAccount {});
    };
    if !codes.read().is_empty() {
        return rsx! {
            div { class: "mx-auto flex min-h-full w-full max-w-lg flex-col justify-between", ShowSpareCodes { codes: codes(), on_done: leave } }
        };
    }
    let found = answer.read().clone();
    rsx! {
        div { class: PAGE,
            ShowBackLink { to: Route::OwnAccount {}, label: "Your account" }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorCard { error } },
                Some(Ok(step)) if !step.is_open => rsx! {
                    h1 { class: TITLE, "This is not open yet" }
                },
                Some(Ok(step)) => rsx! {
                    ShowStep { step, on_codes: move |fresh| { codes.set(fresh); show_top(); } }
                },
            }
        }
    }
}

#[component]
fn ShowStep(step: SecondStep, on_codes: EventHandler<Vec<String>>) -> Element {
    let (pages, toasts) = (use_navigator(), use_toasts());
    let fresh = use_signal(|| None::<StepKey>);
    let show_done = move |text: &'static str| {
        toasts.show(IconName::CircleCheck, text);
        spawn(async move {
            wait_for_millis(SHEET_MILLIS).await;
            pages.replace(Route::OwnAccount {});
        });
    };
    if step.started_at.is_none() {
        return rsx! { ShowSetup { fresh, has_key: step.has_key, on_codes } };
    }
    match fresh() {
        Some(found) => rsx! {
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "Move the codes to your new phone" }
            p { class: "text-base leading-6 text-foreground/80", "The old phone works until you type the first code from the new one" }
            ShowNewKey { found, on_codes: move |_| show_done("Your codes come from the new phone now") }
        },
        None => rsx! {
            ShowStepOn { step, fresh, on_codes, on_off: move |()| show_done("The second step is off") }
        },
    }
}
