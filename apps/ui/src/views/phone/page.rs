use dioxus::prelude::*;

use crate::api::plan_calls::load_plan_week;
use crate::api::plan_types::PostWeek;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::browser_phone::PhoneState;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::format_post_title;
use crate::views::load_state::ShowLoadingRows;
use crate::views::phone::choice::use_phone;
use crate::views::phone::choice::PhoneChoice;
use crate::views::phone::install::ShowInstallSteps;
use crate::views::phone::parts::ShowBlockedNote;
use crate::views::phone::parts::ShowMessageSample;
use crate::views::phone::words::find_next_post;
use crate::views::phone::words::format_first_text;
use crate::views::phone::words::format_message_title;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;

const SAMPLE_TEXT: &str = "Your words and your picture are ready";

#[component]
pub fn ShowReminders(post: String) -> Element {
    let phone = use_phone();
    let answer = use_api(|| load_plan_week(0));
    let week = match &*answer.read() {
        Some(Ok(week)) => Some(week.clone()),
        _ => None,
    };
    let is_loading = answer.read().is_none();
    let look = phone.read_look().filter(|_| !is_loading);
    let has_mail = week.as_ref().is_some_and(|week| week.can_remind);
    rsx! {
        div { class: "mx-auto flex min-h-full w-full max-w-lg flex-col gap-6",
            match look.map(|look| look.state) {
                None => rsx! { ShowLoadingRows {} },
                Some(PhoneState::Install) => rsx! { ShowInstallSteps { post, phone, has_mail } },
                Some(PhoneState::Closed) => rsx! { ShowOtherDevice {} },
                Some(_) => rsx! { ShowFirstQuestion { phone, week } },
            }
        }
    }
}

#[component]
fn ShowOtherDevice() -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { class: TITLE, "Reminders come to your phone" }
            p { class: "text-base leading-6 text-foreground/80", "Open kilat in the browser of your phone. Then open Settings, and turn on the reminders" }
        }
        Link { to: Route::Dashboard {}, class: TEXT_LINK, "Go to Home" }
    }
}

#[component]
fn ShowFirstQuestion(phone: PhoneChoice, week: Option<PostWeek>) -> Element {
    let (pages, toasts) = (use_navigator(), use_toasts());
    let state = phone.read_look().map(|look| look.state);
    use_effect(use_reactive!(|state| {
        if state == Some(PhoneState::On) {
            toasts.show(IconName::CircleCheck, "The reminders are on");
            pages.replace(Route::Dashboard {});
        }
    }));
    let next = week.as_ref().and_then(find_next_post);
    let places = next.map(Post::list_hand_places).unwrap_or_default();
    let sample = next.map_or_else(|| SAMPLE_TEXT.to_string(), format_post_title);
    let stop = move |_| {
        phone.hide();
        pages.replace(Route::Dashboard {});
    };
    rsx! {
        div { class: "flex flex-col gap-6 pt-[12vh] short:pt-4",
            ShowMessageSample { title: format_message_title(&places), text: sample, class: "bg-muted" }
            div { class: "flex flex-col gap-2",
                h1 { class: TITLE, "Get a reminder when it is time to post" }
                p { class: "text-base leading-6 text-foreground/80", "{format_first_text(next)}" }
            }
            if state == Some(PhoneState::Blocked) {
                ShowBlockedNote {}
            }
            ShowProblemBox { attempt: phone.attempt }
        }
        ShowActionBar { class: "gap-1",
            if state != Some(PhoneState::Blocked) {
                button { r#type: "button", class: MAIN, disabled: phone.attempt.is_running(), onclick: move |_| phone.start(), "Turn on reminders" }
            }
            button { r#type: "button", class: TEXT_LINK, onclick: stop, "Not now" }
        }
    }
}
