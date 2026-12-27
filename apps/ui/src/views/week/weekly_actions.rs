use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::ui::long_press::ShowLongPress;

use crate::api::plan_types::PostPlace;
use crate::api::weekly_calls::load_weekly;
use crate::api::weekly_calls::save_weekly;
use crate::api::weekly_calls::stop_weekly;
use crate::api::weekly_types::WeeklyPosts;
use crate::browser::scroll_main_to_top;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::ui::toast::ToastAction;
use crate::ui::toast::Toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::week::weekly::Found;
use crate::views::week::weekly_words::format_start;
use crate::views::week::weekly_words::format_started;

type Choice = (usize, Vec<PostPlace>);

fn start_restore(mut saved: Found, (count, places): Choice, toasts: Toasts) {
    spawn_forever(async move {
        match save_weekly(count, &places).await {
            Ok(weekly) => {
                if let Ok(mut saved) = saved.try_write() {
                    *saved = Some(weekly);
                }
            }
            Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
        }
    });
}

fn start_stop(mut saved: Found, choice: Choice, (attempt, toasts): (Attempt, Toasts)) {
    attempt.start(async move {
        stop_weekly().await?;
        saved.set(Some(load_weekly().await?));
        let undo = move || start_restore(saved, choice.clone(), toasts);
        let action = ToastAction::build("Undo", undo);
        toasts.show_action("kilat makes no more posts on Monday", action);
        Ok(())
    });
}

#[component]
pub fn ShowWeeklyActions(
    weekly: WeeklyPosts,
    saved: Found,
    count: usize,
    places: Vec<PostPlace>,
) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let has_change = weekly.count != count || weekly.places != places;
    let is_on = weekly.is_on;
    let label = if is_on { "Save" } else { format_start(&weekly) };
    let save = move |_| {
        let places = places.clone();
        let mut saved = saved;
        attempt.start(async move {
            let weekly = save_weekly(count, &places).await?;
            let started = (!is_on).then(|| format_started(&weekly));
            let text = started.unwrap_or_else(|| "Saved".to_string());
            saved.set(Some(weekly));
            toasts.show(IconName::CircleCheck, text);
            scroll_main_to_top();
            Ok(())
        });
    };
    let old = (weekly.count, weekly.places.clone());
    let stop = move |()| start_stop(saved, old.clone(), (attempt, toasts));
    rsx! {
        ShowActionBar {
            ShowProblemBox { attempt }
            if !is_on || has_change {
                button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: save, "{label}" }
            }
            if is_on {
                ShowLongPress { label: "Stop", class: "{SECOND} rounded-md px-3", disabled: attempt.is_running(), on_done: stop }
            }
        }
    }
}
