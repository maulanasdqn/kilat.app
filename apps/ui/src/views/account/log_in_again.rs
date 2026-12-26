use dioxus::prelude::*;

use crate::api::account_types::Person;
use crate::api::connection::has_login_ended;
use crate::api::connection::restore_login;
use crate::api::safe_login::LogIn;
use crate::api::session::use_session;
use crate::browser::open_address;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowPasswordField;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::left::open_visit;
use crate::views::safe_login::log_in_code::start_log_in;
use crate::views::safe_login::log_in_code::ShowCodeStep;

const CODE: &str = "Type the code from your phone";
const LINK: &str =
    "min-h-11 cursor-pointer text-base font-semibold text-foreground hover:underline";

#[component]
pub fn ShowLogInAgain() -> Element {
    let person = use_session().person();
    match person {
        Some(person) if has_login_ended() => rsx! { ShowLogInSheet { email: person.email } },
        _ => rsx! {},
    }
}

#[component]
fn ShowLogInSheet(email: String) -> Element {
    let session = use_session();
    let asked = use_signal(|| None::<LogIn>);
    let open = move |person: Person| {
        open_visit(session, person);
        restore_login();
    };
    match asked() {
        Some(log_in) => rsx! {
            ShowSheet { label: CODE, place: SheetPlace::Front,
                h2 { class: "text-2xl font-bold tracking-tight text-foreground", "{CODE}" }
                ShowCodeStep { log_in, on_person: open }
            }
        },
        None => rsx! {
            ShowSheet { label: "Log in again", place: SheetPlace::Front, ShowPasswordStep { email, asked, on_person: open } }
        },
    }
}

#[component]
fn ShowPasswordStep(
    email: String,
    asked: Signal<Option<LogIn>>,
    on_person: EventHandler<Person>,
) -> Element {
    let attempt = use_attempt();
    let password = use_signal(String::new);
    let wanted = email.clone();
    let start = move |event: FormEvent| {
        event.prevent_default();
        start_log_in(attempt, (wanted.clone(), password()), asked, on_person);
    };
    rsx! {
        form { class: "flex flex-col gap-5", onsubmit: start,
            div { class: "space-y-2",
                h2 { class: "text-2xl font-bold tracking-tight text-foreground", "Log in again" }
                p { class: "text-base leading-6 text-foreground/80", "You were away for a while. After this, you are back on this page, and your words are still here" }
            }
            ShowProblemBox { attempt }
            div {
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "Email" }
                p { class: "break-words text-base font-semibold text-foreground", "{email}" }
            }
            ShowPasswordField { password, autocomplete: "current-password" }
            ShowSubmitButton { label: "Log in", is_running: attempt.is_running() }
            div { class: "flex items-center justify-between gap-4",
                button { r#type: "button", class: LINK, onclick: move |_| open_address("/reset-password"), "Set a new password" }
                button { r#type: "button", class: LINK, onclick: move |_| open_address("/log-in"), "Not you?" }
            }
        }
    }
}
