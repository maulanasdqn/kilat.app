use dioxus::prelude::*;

use crate::api::launch_calls::save_launch_visitor;
use crate::api::launch_calls::LaunchRequest;
use crate::browser::load_visit_source;
use crate::browser::move_to_near;
use crate::browser::wait_for_millis;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;
use crate::views::landing::launch_words::format_launch_done;
use crate::views::landing::launch_words::validate_launch_email;
use crate::views::landing::launch_words::LAUNCH_LINE;
use crate::views::landing::shop_form::BUTTON;
use crate::views::landing::shop_form::FIELD;
use crate::views::landing::CLOSED_TITLE;

const FOCUS_MILLIS: u32 = 80;

static EMAIL_TEXT: GlobalSignal<String> = Signal::global(String::new);
static IS_SAVED: GlobalSignal<bool> = Signal::global(|| false);
static CHANGE_KEY: GlobalSignal<Option<String>> = Signal::global(|| None);

async fn save_email() -> Result<(), Problem> {
    let email = validate_launch_email(&EMAIL_TEXT.peek().clone())?;
    let request = LaunchRequest {
        email: email.clone(),
        source: load_visit_source().await,
        key: CHANGE_KEY.peek().clone(),
    };
    let answer = save_launch_visitor(&request).await?;
    *CHANGE_KEY.write() = Some(answer.key);
    *EMAIL_TEXT.write() = email;
    *IS_SAVED.write() = true;
    Ok(())
}

fn move_focus(id: String) {
    dioxus::core::spawn_forever(async move {
        wait_for_millis(FOCUS_MILLIS).await;
        move_to_near(&id);
    });
}

#[component]
pub fn ShowLaunchForm(id: &'static str, #[props(default)] has_title: bool) -> Element {
    let attempt = use_attempt();
    if *IS_SAVED.read() {
        return rsx! { ShowLaunchDone { id } };
    }
    let start = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(async move {
            let result = save_email().await;
            let place = if result.is_ok() { "done" } else { "email" };
            move_focus(format!("{id}-{place}"));
            result
        });
    };
    rsx! {
        div { class: "flex w-full flex-col gap-3 text-left",
            if has_title {
                p { class: "text-base font-semibold leading-6 text-foreground", "{CLOSED_TITLE}" }
            }
            form { method: "post", novalidate: true, class: "flex flex-col gap-3 sm:flex-row", onsubmit: start,
                ShowLaunchField { id, attempt }
                button { r#type: "submit", disabled: attempt.is_running(), class: "{BUTTON} gap-2 disabled:cursor-not-allowed disabled:opacity-60",
                    if attempt.is_running() {
                        ShowIcon { name: IconName::Loader, class: "animate-spin" }
                    }
                    "Tell me when it opens"
                }
            }
            if let Some(problem) = attempt.find_problem() {
                p { id: "{id}-problem", role: "alert", class: "text-[0.9375rem] leading-6 text-destructive", "{problem.title} {problem.detail}" }
            }
            p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{LAUNCH_LINE}" }
        }
    }
}

#[component]
fn ShowLaunchField(id: &'static str, attempt: Attempt) -> Element {
    let has_problem = attempt.has_problem();
    rsx! {
        input {
            id: "{id}-email",
            name: "email",
            r#type: "email",
            autocomplete: "email",
            aria_label: "Your email",
            placeholder: "Your email",
            class: "{FIELD} min-w-0 sm:flex-1",
            value: "{EMAIL_TEXT}",
            aria_invalid: has_problem,
            aria_describedby: has_problem.then(|| format!("{id}-problem")),
            oninput: move |event| {
                *EMAIL_TEXT.write() = event.value();
                attempt.close_problem();
            },
        }
    }
}

#[component]
fn ShowLaunchDone(id: &'static str) -> Element {
    let line = format_launch_done(&EMAIL_TEXT.read());
    let change = move |_| {
        *IS_SAVED.write() = false;
        move_focus(format!("{id}-email"));
    };
    rsx! {
        div { id: "{id}-done", tabindex: -1, role: "status", class: "flex w-full items-start gap-3 rounded-lg bg-muted p-5 text-left outline-none",
            ShowIcon { name: IconName::CircleCheck, class: "mt-0.5 size-6 shrink-0 text-brand" }
            div { class: "flex min-w-0 flex-1 flex-col items-start gap-1",
                p { class: "text-[1.0625rem] font-semibold leading-6 text-foreground", "We will tell you" }
                p { class: "w-full break-words text-base leading-6 text-foreground", "{line}" }
                button { r#type: "button", class: "mt-1 min-h-11 cursor-pointer text-base font-semibold text-foreground underline underline-offset-4", onclick: change, "Change the address" }
            }
        }
    }
}
