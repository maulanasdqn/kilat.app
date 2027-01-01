use dioxus::prelude::*;

use crate::api::account_types::Person;
use crate::api::safe_login::LogIn;
use crate::api::session::use_session;
use crate::api::session::TypedLogin;
use crate::api::session::Visit;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowEmailField;
use crate::views::account::fields::ShowPasswordField;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::DOOR_LINK;
use crate::views::account::left::open_left_page;
use crate::views::account::sign_up::ShowSignedInNote;
use crate::views::safe_login::log_in_code::start_log_in;
use crate::views::safe_login::log_in_code::ShowLogInCode;

const HOME_DETAIL: &str = "Your boards and the shops you follow are where you left them.";

#[component]
pub fn ShowLogIn() -> Element {
    let navigator = use_navigator();
    if matches!((use_session().visit)(), Visit::Person(_)) {
        return rsx! { ShowSignedInNote {} };
    }
    rsx! {
        ShowLogInForm { title: "Welcome back", on_done: move |()| { navigator.replace(Route::Dashboard {}); } }
    }
}

#[component]
pub fn ShowLogInForm(
    title: String,
    #[props(default = HOME_DETAIL)] detail: &'static str,
    on_done: EventHandler<()>,
) -> Element {
    let session = use_session();
    let mut asked = use_signal(|| None::<LogIn>);
    let open = move |person: Person| {
        if !open_left_page(&person) {
            on_done.call(());
            session.open(person);
        }
    };
    match asked() {
        Some(log_in) => rsx! {
            ShowLogInCode { log_in, on_person: open, on_back: move |()| asked.set(None) }
        },
        None => rsx! { ShowPasswordStep { title, detail, asked, on_person: open } },
    }
}

#[component]
fn ShowPasswordStep(
    title: String,
    detail: &'static str,
    asked: Signal<Option<LogIn>>,
    on_person: EventHandler<Person>,
) -> Element {
    let attempt = use_attempt();
    let TypedLogin { email, password } = use_session().typed;
    let start = move |event: FormEvent| {
        event.prevent_default();
        start_log_in(attempt, (email(), password()), asked, on_person);
    };
    rsx! {
        form { method: "post", onsubmit: start,
            ShowAccountFrame {
                has_panel: true,
                title,
                detail,
                actions: rsx! {
                    ShowSubmitButton { label: "Log in", is_running: attempt.is_running(), is_compact: true }
                    Link { to: Route::SignUp { shop: String::new() }, class: DOOR_LINK, "No account yet? Create one" }
                },
                ShowProblemBox { attempt }
                ShowEmailField { email }
                ShowPasswordField {
                    password,
                    autocomplete: "current-password",
                    label_end: rsx! { ShowResetLink {} },
                }
            }
        }
    }
}

#[component]
fn ShowResetLink() -> Element {
    rsx! {
        Link { to: Route::ResetPassword {}, class: "-my-3 inline-flex min-h-11 items-center text-[0.9375rem] text-muted-foreground hover:text-foreground hover:underline", "Set a new password" }
    }
}
