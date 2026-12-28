use dioxus::prelude::*;

use crate::api::mail_calls::send_link_choice;
use crate::api::mail_calls::YES_KIND;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::TEXT_LINK;

const ACTION: &str = "h-12 w-full cursor-pointer rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:opacity-90 disabled:opacity-60";
const SECOND: &str = "h-12 w-full cursor-pointer rounded-lg border border-border text-base font-semibold text-foreground hover:bg-muted disabled:opacity-60";

#[derive(Clone, Copy, Debug, PartialEq)]
enum StopState {
    Open,
    Stopped,
    Started,
}

fn find_mail_name(kind: &str) -> &'static str {
    match kind {
        YES_KIND => "Posts that wait for your yes",
        "due" => "When it is time to post",
        "trial" => "About your trial",
        "weekly" => "What competitors changed, on Monday",
        "work" => "When a teammate gives you work",
        _ => "What needs you, once a day",
    }
}

fn find_words(state: StopState) -> (&'static str, &'static str) {
    match state {
        StopState::Open => ("Do you want to stop this email?", "Stop this email"),
        StopState::Stopped => ("We stopped this email", "Send it to me again"),
        StopState::Started => ("You get this email again", "Stop this email"),
    }
}

#[component]
pub fn ShowStopEmails(kind: ReadSignal<String>, code: ReadSignal<String>) -> Element {
    let mut state = use_signal(|| StopState::Open);
    let attempt = use_attempt();
    let toggle = move |_| {
        attempt.start(async move {
            let is_on = *state.peek() == StopState::Stopped;
            send_link_choice((&kind(), &code()), is_on).await?;
            state.set(if is_on {
                StopState::Started
            } else {
                StopState::Stopped
            });
            Ok(())
        });
    };
    let (title, label) = find_words(state());
    let class = if state() == StopState::Open {
        ACTION
    } else {
        SECOND
    };
    rsx! {
        ShowAccountFrame {
            title,
            detail: find_mail_name(&kind()),
            actions: rsx! {
                button { r#type: "button", class, disabled: attempt.is_running(), onclick: toggle, "{label}" }
                if kind() != YES_KIND {
                    a { href: "/settings?part=emails", class: TEXT_LINK, "Choose your emails" }
                }
            },
            ShowProblemBox { attempt }
        }
    }
}
