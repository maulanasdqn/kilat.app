use dioxus::prelude::*;

use crate::api::account_types::Credentials;
use crate::api::account_types::Person;
use crate::api::client::send_json;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::validate_password;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowEmailField;
use crate::views::account::fields::ShowPasswordField;
use crate::views::account::fields::PASSWORD_HINT;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::account::log_in::ShowLogInForm;
use crate::views::landing::find_shop_name;
use crate::views::landing::ShowLanding;
use crate::views::setup::save_wanted_shop;

#[component]
pub fn ShowDoor() -> Element {
    let mut has_account = use_session().has_old_login;
    if has_account() {
        return rsx! { ShowLogInForm { title: "Welcome back", on_done: |()| {} } };
    }
    if matches!(use_route::<Route>(), Route::Dashboard {}) {
        return rsx! { ShowLanding {} };
    }
    rsx! { ShowSignUpForm { on_log_in: move |()| has_account.set(true) } }
}

#[component]
pub fn ShowSignUp(shop: String) -> Element {
    rsx! { ShowSignUpForm { shop: find_shop_name(&shop) } }
}

fn build_detail(shop: Option<&str>) -> String {
    match shop {
        Some(shop) => {
            format!("Create your account. Then we read {shop} and show you the ads that fit.")
        }
        None => "Save the good ones and follow the shops you want to beat.".to_string(),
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
    #[props(default)] shop: Option<String>,
) -> Element {
    let detail = build_detail(shop.as_deref());
    let session = use_session();
    let navigator = use_navigator();
    let attempt = use_attempt();
    let email = use_signal(String::new);
    let password = use_signal(String::new);
    let start = move |event: FormEvent| {
        event.prevent_default();
        let shop = shop.clone();
        attempt.start(async move {
            let person = create_account(email(), password()).await?;
            save_wanted_shop(shop);
            navigator.replace(Route::Welcome {});
            session.open(person);
            Ok(())
        });
    };
    if matches!((session.visit)(), Visit::Person(_)) && !attempt.is_running() {
        return rsx! { ShowSignedInNote {} };
    }
    rsx! {
        form { method: "post", onsubmit: start,
            ShowAccountFrame {
                has_panel: true,
                title: "See the ads that run in your market",
                detail,
                actions: rsx! {
                    ShowSubmitButton { label: "Create account", is_running: attempt.is_running() }
                    ShowLogInLink { on_log_in }
                },
                ShowProblemBox { attempt }
                ShowEmailField { email }
                ShowPasswordField { password, autocomplete: "new-password", hint: PASSWORD_HINT }
            }
        }
    }
}

#[component]
fn ShowLogInLink(on_log_in: Option<EventHandler<()>>) -> Element {
    let label = "I already have an account";
    if let Some(on_log_in) = on_log_in {
        return rsx! {
            button { r#type: "button", class: TEXT_LINK, onclick: move |_| on_log_in.call(()), "{label}" }
        };
    }
    rsx! { Link { to: Route::LogIn {}, class: TEXT_LINK, "{label}" } }
}

#[component]
pub fn ShowSignedInNote() -> Element {
    rsx! {
        ShowAccountFrame {
            has_panel: true,
            title: "You are logged in",
            actions: rsx! { Link { to: Route::Dashboard {}, class: TEXT_LINK, "Open kilat" } },
        }
    }
}
