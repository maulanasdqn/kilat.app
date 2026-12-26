use dioxus::prelude::*;

use crate::api::account_types::Credentials;
use crate::api::account_types::Person;
use crate::api::client::send_json;
use crate::api::public_settings::use_public_settings;
use crate::api::session::use_session;
use crate::api::session::TypedLogin;
use crate::api::session::Visit;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::validate_password;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowEmailField;
use crate::views::account::fields::ShowPasswordField;
use crate::views::account::fields::PASSWORD_HINT;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::DOOR_LINK;
use crate::views::account::log_in::ShowLogInForm;
use crate::views::account::page_door::find_door_words;
use crate::views::account::page_door::DoorWords;
use crate::views::landing::format_trial_line;
use crate::views::landing::read_shop_address;
use crate::views::landing::ShopAddress;
use crate::views::landing::ShowLanding;
use crate::views::landing::ShowLaunchForm;
use crate::views::landing::ShowLegalLinks;
use crate::views::landing::CLOSED_TITLE;
use crate::views::setup::save_wanted_start;

const MAIN_LINK: &str =
    "motion-press flex h-11 w-full cursor-pointer items-center justify-center rounded-full \
    bg-primary text-sm font-medium text-primary-foreground hover:bg-primary/85";

const BOX_LINK: &str =
    "motion-press mt-3 flex h-11 w-full cursor-pointer items-center justify-center rounded-full \
    border border-foreground/40 text-sm font-medium text-foreground hover:bg-foreground/10";

#[component]
pub fn ShowDoor() -> Element {
    let mut has_account = use_session().has_old_login;
    let route = use_route::<Route>();
    if let Some(DoorWords { title, detail }) = find_door_words(&route) {
        return rsx! { ShowLogInForm { title, detail, on_done: |()| {} } };
    }
    if has_account() {
        return rsx! { ShowLogInForm { title: "Welcome back", on_done: |()| {} } };
    }
    if matches!(route, Route::Dashboard {}) {
        return rsx! { ShowLanding {} };
    }
    rsx! { ShowSignUpForm { on_log_in: move |()| has_account.set(true) } }
}

#[component]
pub fn ShowSignUp(shop: String) -> Element {
    rsx! { ShowSignUpForm { shop: read_shop_address(&shop) } }
}

fn build_detail(shop: &ShopAddress) -> String {
    match shop {
        ShopAddress::Website(shop) => {
            format!("Create your account. Then we read {shop} and show you the ads that fit.")
        }
        ShopAddress::Social => "Create your account. Then tell us what you sell.".to_string(),
        _ => "Save the good ones and follow the shops you want to beat.".to_string(),
    }
}

async fn create_account(email: String, password: String) -> Result<Person, Problem> {
    validate_password(&password)?;
    let body = Credentials { email, password };
    Ok(send_json("/account", &body).await?)
}

#[component]
fn ShowSignUpForm(
    #[props(default)] on_log_in: Option<EventHandler<()>>,
    #[props(default = ShopAddress::Empty)] shop: ShopAddress,
) -> Element {
    let detail = build_detail(&shop);
    let settings = use_public_settings();
    let is_open = settings.is_sign_up_open;
    let trial = format_trial_line(settings.plans.as_ref());
    let session = use_session();
    let navigator = use_navigator();
    let attempt = use_attempt();
    let TypedLogin { email, password } = session.typed;
    let start = move |event: FormEvent| {
        event.prevent_default();
        let shop = shop.clone();
        attempt.start(async move {
            let person = create_account(email(), password()).await?;
            save_wanted_start(shop);
            navigator.replace(Route::Welcome {});
            session.open(person);
            Ok(())
        });
    };
    if matches!((session.visit)(), Visit::Person(_)) && !attempt.is_running() {
        return rsx! { ShowSignedInNote {} };
    }
    if !is_open {
        return rsx! { ShowClosedNote { on_log_in } };
    }
    rsx! {
        form { method: "post", onsubmit: start,
            ShowSignUpFrame { detail, trial, attempt, on_log_in, email, password }
        }
    }
}

#[component]
fn ShowSignUpFrame(
    detail: String,
    trial: String,
    attempt: Attempt,
    on_log_in: Option<EventHandler<()>>,
    email: Signal<String>,
    password: Signal<String>,
) -> Element {
    let is_email_used = attempt
        .find_problem()
        .is_some_and(|problem| problem.is_conflict);
    rsx! {
        ShowAccountFrame {
            has_panel: true,
            title: "See the ads that run in your market",
            detail,
            actions: rsx! {
                ShowSubmitButton { label: "Create account", is_running: attempt.is_running(), is_round: true }
                p { class: "text-center text-xs leading-5 text-muted-foreground", "{trial}" }
                ShowLogInLink { on_log_in }
                ShowLegalLinks {}
            },
            ShowProblemBox {
                attempt,
                action: is_email_used.then(|| rsx! { ShowLogInLink { on_log_in, label: "Log in", look: BOX_LINK } }),
            }
            ShowEmailField { email }
            ShowPasswordField { password, autocomplete: "new-password", hint: PASSWORD_HINT }
        }
    }
}

#[component]
fn ShowClosedNote(on_log_in: Option<EventHandler<()>>) -> Element {
    if use_public_settings().is_launch_open {
        return rsx! {
            ShowAccountFrame {
                has_panel: true,
                title: CLOSED_TITLE,
                actions: rsx! {
                    ShowLogInLink { on_log_in }
                    ShowLegalLinks {}
                },
                ShowLaunchForm { id: "launch-door" }
            }
        };
    }
    rsx! {
        ShowAccountFrame {
            has_panel: true,
            title: CLOSED_TITLE,
            detail: "You can log in when you have an account.",
            actions: rsx! {
                ShowLogInLink { on_log_in, label: "Log in", look: MAIN_LINK }
                ShowLegalLinks {}
            },
        }
    }
}

#[component]
fn ShowLogInLink(
    on_log_in: Option<EventHandler<()>>,
    #[props(default = "Have an account? Log in")] label: &'static str,
    #[props(default = DOOR_LINK)] look: &'static str,
) -> Element {
    if let Some(on_log_in) = on_log_in {
        return rsx! {
            button { r#type: "button", class: look, onclick: move |_| on_log_in.call(()), "{label}" }
        };
    }
    rsx! { Link { to: Route::LogIn {}, class: look, "{label}" } }
}

#[component]
pub fn ShowSignedInNote() -> Element {
    rsx! {
        ShowAccountFrame {
            has_panel: true,
            title: "You are logged in",
            actions: rsx! { Link { to: Route::Dashboard {}, class: MAIN_LINK, "Open kilat" } },
        }
    }
}
