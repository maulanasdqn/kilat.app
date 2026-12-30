use dioxus::prelude::*;

use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::api::team::accept_invite;
use crate::api::team::create_member;
use crate::api::team::load_invite;
use crate::api::team::Invite;
use crate::browser::open_address;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::validate_password;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowPasswordField;
use crate::views::account::fields::PASSWORD_HINT;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::DOOR_LINK;
use crate::views::account::log_in::ShowLogInForm;
use crate::views::load_state::ShowSplashScreen;
use crate::views::team::words::format_join_detail;
use crate::views::team::words::format_join_title;

const HOME: &str = "/";
const JOIN: &str = "Join the team";
const LOG_IN: &str = "Log in with the email that got the invite. Then you join the team.";

#[component]
pub fn ShowJoin(token: String) -> Element {
    let visit = (use_session().visit)();
    let wanted = token.clone();
    let answer = use_api(move || load_invite(wanted.clone()));
    let found = answer.read().clone();
    let invite = match (found, &visit) {
        (None, _) | (_, Visit::Loading | Visit::Failed(_)) => {
            return rsx! { ShowSplashScreen {} };
        }
        (Some(Err(error)), Visit::Person(_)) => {
            return rsx! { ShowUsedInvite { token, detail: error.to_string() } };
        }
        (Some(Err(error)), _) => {
            return rsx! { ShowOldInvite { detail: error.to_string(), is_logged_out: true } };
        }
        (Some(Ok(invite)), _) => invite,
    };
    match visit {
        Visit::Person(person) if person.email == invite.email => {
            rsx! { ShowJoinStep { token, invite } }
        }
        Visit::Person(person) => rsx! { ShowOtherPerson { invite, email: person.email } },
        _ if invite.has_account => rsx! { ShowInviteLogIn { invite } },
        _ => rsx! { ShowNewMember { token, invite } },
    }
}

#[component]
fn ShowOldInvite(detail: String, #[props(default)] is_logged_out: bool) -> Element {
    rsx! {
        ShowAccountFrame {
            has_panel: true,
            title: "This invite does not work",
            detail,
            actions: rsx! {
                if is_logged_out {
                    Link { to: Route::LogIn {}, class: DOOR_LINK, "Log in" }
                } else {
                    Link { to: Route::Dashboard {}, class: DOOR_LINK, "Open kilat" }
                }
            },
        }
    }
}

#[component]
fn ShowUsedInvite(token: String, detail: String) -> Element {
    let session = use_session();
    let opened = use_resource(move || {
        let token = token.clone();
        async move {
            let person = accept_invite(token).await.ok()?;
            session.open(person);
            open_address(HOME);
            Some(())
        }
    });
    if matches!(*opened.read(), Some(None)) {
        return rsx! { ShowOldInvite { detail } };
    }
    rsx! { ShowSplashScreen {} }
}

#[component]
fn ShowInviteLogIn(invite: Invite) -> Element {
    let mut email = use_session().typed.email;
    let wanted = invite.email.clone();
    use_hook(move || email.set(wanted));
    rsx! { ShowLogInForm { title: format_join_title(&invite), detail: LOG_IN, on_done: |()| {} } }
}

#[component]
fn ShowJoinStep(token: String, invite: Invite) -> Element {
    let attempt = use_attempt();
    let session = use_session();
    let start = move |event: FormEvent| {
        event.prevent_default();
        let token = token.clone();
        attempt.start(async move {
            let person = accept_invite(token).await?;
            session.open(person);
            open_address(HOME);
            Ok(())
        });
    };
    rsx! {
        form { method: "post", onsubmit: start,
            ShowAccountFrame {
                has_panel: true,
                title: format_join_title(&invite),
                detail: format_join_detail(&invite),
                actions: rsx! {
                    ShowSubmitButton { label: JOIN, is_running: attempt.is_running(), is_compact: true }
                },
                ShowProblemBox { attempt }
            }
        }
    }
}

#[component]
fn ShowNewMember(token: String, invite: Invite) -> Element {
    let attempt = use_attempt();
    let session = use_session();
    let password = session.typed.password;
    let start = move |event: FormEvent| {
        event.prevent_default();
        let token = token.clone();
        attempt.start(async move {
            let words = password.peek().clone();
            validate_password(&words)?;
            let person = create_member(token, words).await?;
            session.open(person);
            open_address(HOME);
            Ok(())
        });
    };
    rsx! {
        form { method: "post", onsubmit: start,
            ShowAccountFrame {
                has_panel: true,
                title: format_join_title(&invite),
                detail: format_join_detail(&invite),
                actions: rsx! {
                    ShowSubmitButton { label: JOIN, is_running: attempt.is_running(), is_compact: true }
                },
                ShowProblemBox { attempt }
                input { r#type: "email", name: "email", autocomplete: "username", value: "{invite.email}", readonly: true, hidden: true }
                ShowPasswordField { password, autocomplete: "new-password", hint: PASSWORD_HINT }
            }
        }
    }
}

#[component]
fn ShowOtherPerson(invite: Invite, email: String) -> Element {
    let attempt = use_attempt();
    let session = use_session();
    let start = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(async move { Ok(session.close().await?) });
    };
    rsx! {
        form { method: "post", onsubmit: start,
            ShowAccountFrame {
                has_panel: true,
                title: "This invite is for a different email",
                detail: format!("It is for {}. You are logged in with {email}", invite.email),
                actions: rsx! {
                    ShowSubmitButton { label: "Log out and go on", is_running: attempt.is_running(), is_compact: true }
                    Link { to: Route::Dashboard {}, class: DOOR_LINK, "Stay in your account" }
                },
                ShowProblemBox { attempt }
            }
        }
    }
}
