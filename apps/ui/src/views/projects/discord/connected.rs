use dioxus::prelude::*;

use crate::api::discord_calls::connect_discord;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::api::word_store::load_words;
use crate::browser::hide_address_values;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::log_in::ShowLogInForm;
use crate::views::load_state::ShowSplashScreen;
use crate::views::projects::discord::steps::open_discord;
use crate::views::projects::discord::steps::PROJECT_KEY;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;

const REFUSED: &str = "Discord did not connect";
const REFUSED_DETAIL: &str = "You said no in Discord, or the login is too old. Nothing changed";

#[component]
pub fn ShowConnectedDiscord(code: String, state: String) -> Element {
    let (code, state) = use_hook(|| (code, state));
    use_effect(hide_address_values);
    match (use_session().visit)() {
        Visit::Person(_) => rsx! { ShowLoginTurn { code, state } },
        Visit::Visitor => rsx! {
            ShowLogInForm { title: "Log in to connect Discord", on_done: move |()| {} }
        },
        Visit::Loading | Visit::Failed(_) => rsx! { ShowSplashScreen {} },
    }
}

#[component]
fn ShowLoginTurn(code: String, state: String) -> Element {
    let (attempt, toasts, pages) = (use_attempt(), use_toasts(), navigator());
    use_hook(move || {
        attempt.start(async move {
            if code.is_empty() || state.is_empty() {
                return Err(Problem::build(REFUSED, REFUSED_DETAIL));
            }
            let id = connect_discord(&state, &code).await?;
            toasts.show(IconName::CircleCheck, "Discord is connected");
            pages.replace(Route::ProjectRequests { id });
            Ok(())
        });
    });
    let project = use_resource(|| load_words::<String>(PROJECT_KEY));
    let Some(problem) = attempt.find_problem() else {
        return rsx! { ShowSplashScreen {} };
    };
    rsx! {
        ShowAccountFrame {
            title: problem.title,
            detail: problem.detail,
            actions: rsx! {
                if let Some(id) = project() {
                    if let Some(id) = id {
                        button { r#type: "button", class: MAIN, onclick: move |_| open_discord(attempt, id.clone()), "Try again" }
                        Link { to: Route::Projects {}, class: SECOND, "Open your projects" }
                    } else {
                        Link { to: Route::Projects {}, class: MAIN, "Open your projects" }
                    }
                }
            },
        }
    }
}
