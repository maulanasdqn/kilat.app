use dioxus::prelude::*;

use crate::api::account_types::Person;
use crate::api::safe_login::open_account;
use crate::api::safe_login::LogIn;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::safe_login::code_question::ShowCodeQuestion;

const DETAIL: &str = "Open your code app, and look for kilat. The code has 6 digits";
const HINT: &str = "After the last digit, you are in";

pub fn start_log_in(
    attempt: Attempt,
    (email, password): (String, String),
    mut asked: Signal<Option<LogIn>>,
    on_person: EventHandler<Person>,
) {
    let log_in = LogIn {
        email,
        password,
        code: None,
    };
    attempt.start(async move {
        match open_account(&log_in).await? {
            Some(person) => on_person.call(person),
            None => asked.set(Some(log_in)),
        }
        Ok(())
    });
}

#[component]
pub fn ShowLogInCode(
    log_in: LogIn,
    on_person: EventHandler<Person>,
    on_back: EventHandler<()>,
) -> Element {
    rsx! {
        ShowAccountFrame {
            has_panel: true,
            title: "Type the code from your phone",
            detail: DETAIL,
            on_back,
            actions: rsx! {},
            ShowCodeStep { log_in, on_person }
        }
    }
}

#[component]
pub fn ShowCodeStep(log_in: LogIn, on_person: EventHandler<Person>) -> Element {
    let attempt = use_attempt();
    let start = move |code: String| {
        let wanted = LogIn {
            code: Some(code),
            ..log_in.clone()
        };
        attempt.start(async move {
            if let Some(person) = open_account(&wanted).await? {
                on_person.call(person);
            }
            Ok(())
        });
    };
    rsx! { ShowCodeQuestion { attempt, hint: HINT, on_code: start } }
}
