use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::mail_calls::send_link_choice;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::TEXT_LINK;
use crate::views::load_state::ShowSplashScreen;

const ACTION: &str = "h-12 w-full cursor-pointer rounded-lg border border-border text-base font-semibold text-foreground hover:bg-muted disabled:opacity-60";

fn find_mail_name(kind: &str) -> &'static str {
    match kind {
        "due" => "when it is time to post",
        "trial" => "before your trial ends",
        _ => "about what needs you",
    }
}

#[component]
pub fn ShowStopEmails(kind: ReadSignal<String>, code: ReadSignal<String>) -> Element {
    let mut is_on = use_signal(|| false);
    let attempt = use_attempt();
    let answer =
        use_resource(move || async move { send_link_choice((&kind(), &code()), false).await });
    let toggle = move |_| {
        attempt.start(async move {
            let next = !*is_on.peek();
            send_link_choice((&kind(), &code()), next).await?;
            is_on.set(next);
            Ok(())
        });
    };
    let name = find_mail_name(&kind());
    let (title, detail, label) = match &*answer.read() {
        None => return rsx! { ShowSplashScreen {} },
        Some(Err(error)) => return rsx! { ShowOldLink { error: error.clone() } },
        Some(Ok(())) if is_on() => (
            "You get this email again",
            format!("We email you {name}"),
            "Stop this email",
        ),
        Some(Ok(())) => (
            "We stopped this email",
            format!("We do not email you {name} any more"),
            "Send it to me again",
        ),
    };
    rsx! {
        ShowAccountFrame {
            title,
            detail,
            actions: rsx! {
                button { r#type: "button", class: ACTION, disabled: attempt.is_running(), onclick: toggle, "{label}" }
                Link { to: Route::Settings {}, class: TEXT_LINK, "Choose your emails" }
            },
            ShowProblemBox { attempt }
        }
    }
}

#[component]
fn ShowOldLink(error: ApiError) -> Element {
    rsx! {
        ShowAccountFrame {
            title: "We could not stop this email",
            detail: error.to_string(),
            actions: rsx! { Link { to: Route::Settings {}, class: TEXT_LINK, "Open Settings" } },
        }
    }
}
