use dioxus::prelude::*;

use crate::api::public_settings::use_public_settings;
use crate::browser::move_to_field;
use crate::browser::wait_for_millis;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::safe_login::words::is_full;
use crate::views::safe_login::words::read_digits;

const FIELD_ID: &str = "code";
const RENDER_MILLIS: u32 = 80;
const DIGITS: &str = "h-14 w-full rounded-lg border border-muted-foreground/75 bg-card px-4 \
    text-2xl font-semibold tracking-[0.25em] tabular-nums text-foreground \
    placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring";
const HINT: &str = "text-[0.9375rem] leading-[1.375rem] text-muted-foreground";
const ROW: &str = "flex min-h-14 w-full cursor-pointer items-center text-left text-base \
    font-semibold text-foreground hover:underline";

fn show_field() {
    spawn(async move {
        wait_for_millis(RENDER_MILLIS).await;
        move_to_field(FIELD_ID);
    });
}

fn use_digits(attempt: Attempt, is_first: bool) -> Signal<String> {
    let mut digits = use_signal(String::new);
    use_effect(move || {
        if attempt.has_problem() {
            digits.set(String::new());
            show_field();
        }
    });
    use_hook(move || {
        if is_first {
            show_field();
        }
    });
    digits
}

#[component]
pub fn ShowCodeField(
    label: &'static str,
    hint: &'static str,
    attempt: Attempt,
    on_code: EventHandler<String>,
    #[props(default)] is_first: bool,
) -> Element {
    let mut digits = use_digits(attempt, is_first);
    let read = move |event: FormEvent| {
        let typed = read_digits(&event.value());
        let is_new = typed != *digits.peek();
        digits.set(typed.clone());
        if is_new && is_full(&typed) {
            on_code.call(typed);
        }
    };
    rsx! {
        div { class: "flex flex-col gap-3",
            input {
                id: FIELD_ID,
                name: FIELD_ID,
                r#type: "text",
                inputmode: "numeric",
                autocomplete: "one-time-code",
                aria_label: label,
                aria_describedby: "code-hint",
                readonly: attempt.is_running(),
                placeholder: "000000",
                class: DIGITS,
                value: "{digits}",
                oninput: read,
            }
            p { id: "code-hint", role: "status", class: HINT,
                if attempt.is_running() { "kilat checks the code" } else { "{hint}" }
            }
        }
    }
}

#[component]
pub fn ShowCodeQuestion(
    attempt: Attempt,
    hint: &'static str,
    on_code: EventHandler<String>,
) -> Element {
    let mut is_spare = use_signal(|| false);
    let mut is_lost = use_signal(|| false);
    let support = use_public_settings().support_email;
    let toggle = move |_| {
        attempt.close_problem();
        is_spare.toggle();
    };
    rsx! {
        ShowProblemBox { attempt }
        if is_spare() {
            ShowSpareField { attempt, on_code }
        } else {
            ShowCodeField { label: "Code from your phone", hint, attempt, on_code, is_first: true }
        }
        div { class: "divide-y divide-border border-y border-border",
            button { r#type: "button", class: ROW, onclick: toggle,
                if is_spare() { "Use a code from your phone" } else { "Use a backup code" }
            }
            if let Some(support) = support {
                div {
                    button { r#type: "button", class: ROW, aria_expanded: is_lost(), onclick: move |_| is_lost.toggle(), "I have no phone and no backup code" }
                    if is_lost() {
                        p { class: "pb-4 text-base leading-6 text-foreground/80",
                            "Write to "
                            a { href: "mailto:{support}", class: "break-words font-semibold text-foreground underline underline-offset-4", "{support}" }
                            " from the email of your account"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowSpareField(attempt: Attempt, on_code: EventHandler<String>) -> Element {
    let mut code = use_signal(String::new);
    use_hook(show_field);
    let start = move |event: FormEvent| {
        event.prevent_default();
        event.stop_propagation();
        on_code.call(code());
    };
    rsx! {
        form { class: "flex flex-col gap-3", onsubmit: start,
            label { r#for: FIELD_ID, class: "text-base font-semibold text-foreground", "Backup code" }
            input {
                id: FIELD_ID,
                name: "backup-code",
                r#type: "text",
                autocomplete: "off",
                autocapitalize: "none",
                spellcheck: false,
                required: true,
                class: FIELD,
                value: "{code}",
                oninput: move |event| code.set(event.value()),
            }
            p { class: HINT, "Each backup code works one time" }
            ShowSubmitButton { label: "Continue", is_running: attempt.is_running() }
        }
    }
}
