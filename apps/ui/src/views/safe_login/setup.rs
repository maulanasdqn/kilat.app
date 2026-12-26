use dioxus::prelude::*;

use crate::api::safe_login::create_step_key;
use crate::api::safe_login::start_second_step;
use crate::api::safe_login::CodePicture;
use crate::api::safe_login::OwnerProof;
use crate::api::safe_login::StepKey;
use crate::browser::copy_to_clipboard;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowPasswordField;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;
use crate::views::safe_login::code_question::ShowCodeField;

const TEXT: &str = "text-base leading-6 text-foreground/80";
const NOTE: &str = "text-[0.9375rem] leading-[1.375rem] text-muted-foreground";
const PART: &str = "text-xl font-bold text-foreground";
const LINK: &str = "inline-flex min-h-11 cursor-pointer items-center self-center text-base \
    font-semibold text-foreground underline underline-offset-4 mouse:self-start";

#[component]
pub fn ShowSetup(
    fresh: Signal<Option<StepKey>>,
    has_key: bool,
    on_codes: EventHandler<Vec<String>>,
) -> Element {
    let mut is_code_open = use_signal(|| has_key);
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "Keep others out of your account" }
            p { class: TEXT, "When you log in, kilat also asks for a code from your phone. Your password alone is not enough" }
        }
        match fresh() {
            None if is_code_open() => rsx! {
                div { class: "flex max-w-md flex-col gap-4",
                    ShowFirstCode { title: "Type the 6 digits from the app", on_codes }
                    button { r#type: "button", class: LINK, onclick: move |_| is_code_open.set(false), "Show the key again" }
                }
            },
            None => rsx! { ShowOwnerPassword { fresh } },
            Some(found) => rsx! { ShowNewKey { found, on_codes } },
        }
    }
}

#[component]
fn ShowOwnerPassword(fresh: Signal<Option<StepKey>>) -> Element {
    let attempt = use_attempt();
    let password = use_signal(String::new);
    let start = move |event: FormEvent| {
        event.prevent_default();
        let mut fresh = fresh;
        attempt.start(async move {
            let found = create_step_key(OwnerProof::Password(password())).await?;
            fresh.set(Some(found));
            Ok(())
        });
    };
    rsx! {
        form { method: "post", class: "flex max-w-md flex-col gap-4", onsubmit: start,
            ShowProblemBox { attempt }
            ShowPasswordField { password, autocomplete: "current-password", is_box: true, hint: "kilat asks for it so that only you can turn this on" }
            ShowSubmitButton { label: "Continue", is_running: attempt.is_running() }
        }
    }
}

#[component]
fn ShowFirstCode(title: &'static str, on_codes: EventHandler<Vec<String>>) -> Element {
    let attempt = use_attempt();
    let start = move |code: String| {
        attempt.start(async move {
            let codes = start_second_step(code).await?;
            on_codes.call(codes);
            Ok(())
        });
    };
    rsx! {
        div { class: "flex flex-col gap-3",
            h2 { class: PART, "{title}" }
            ShowProblemBox { attempt }
            ShowCodeField { label: "The 6 digits from the app", hint: "After the last digit, kilat checks the code by itself", attempt, on_code: start }
        }
    }
}

#[component]
pub fn ShowNewKey(found: StepKey, on_codes: EventHandler<Vec<String>>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-6 mouse:lg:flex-row mouse:lg:gap-12",
            div { class: "hidden mouse:block", ShowPicture { picture: found.picture.clone() } }
            div { class: "flex min-w-0 max-w-md flex-1 flex-col gap-6",
                if found.has_old_key {
                    p { class: "rounded-lg bg-muted p-4 text-base leading-6 text-foreground", "Remove the old kilat entry from your code app, and add this one" }
                }
                ShowKeyPart { found }
                ShowFirstCode { title: "2. Type the 6 digits from the app", on_codes }
            }
        }
    }
}

#[component]
fn ShowKeyPart(found: StepKey) -> Element {
    let toasts = use_toasts();
    let StepKey { key, address, .. } = found;
    let copy = move |_| {
        copy_to_clipboard(&key);
        toasts.show(
            IconName::Copy,
            "You copied the key. Paste it in your code app",
        );
    };
    rsx! {
        div { class: "flex flex-col gap-3",
            div { class: "hidden flex-col gap-1 mouse:flex",
                h2 { class: PART, "1. Scan this with your phone" }
                p { class: TEXT, "Use the camera of an iPhone, or a code app like Google Authenticator" }
            }
            div { class: "flex flex-col gap-3 mouse:hidden",
                h2 { class: PART, "1. Add kilat to your code app" }
                a { href: "{address}", class: MAIN, "Open my code app" }
            }
            button { r#type: "button", class: LINK, onclick: copy, "Copy the key" }
            p { class: "{NOTE} mouse:hidden", "No code app yet? An iPhone has Passwords. For Android, get Google Authenticator" }
        }
    }
}

#[component]
fn ShowPicture(picture: CodePicture) -> Element {
    let CodePicture { size, path } = picture;
    rsx! {
        svg { class: "size-64 rounded-lg bg-white", role: "img", "aria-label": "The key as a picture for your phone", view_box: "0 0 {size} {size}", shape_rendering: "crispEdges",
            path { d: "{path}", fill: "#111111" }
        }
    }
}
