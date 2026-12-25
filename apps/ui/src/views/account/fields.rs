use dioxus::prelude::*;

pub const PASSWORD_HINT: &str = "At least 10 characters. Any characters are fine.";
pub const FIELD: &str =
    "h-12 w-full rounded-lg border border-muted-foreground/75 bg-card px-4 text-base \
    text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const ROUND_FIELD: &str =
    "h-11 w-full rounded-full border border-muted-foreground/75 bg-card px-4 text-base text-foreground \
    shadow-xs transition-colors focus-visible:border-foreground/40 focus-visible:outline-none \
    focus-visible:ring-4 focus-visible:ring-ring/15 sm:text-sm";
const ROUND_LABEL: &str = "block text-sm font-medium text-foreground";

#[component]
pub fn ShowEmailField(email: Signal<String>) -> Element {
    rsx! {
        div { class: "space-y-1.5",
            label { r#for: "email", class: ROUND_LABEL, "Email" }
            input {
                id: "email",
                name: "email",
                r#type: "email",
                autocomplete: "email",
                required: true,
                class: ROUND_FIELD,
                value: "{email}",
                oninput: move |event| email.set(event.value()),
            }
        }
    }
}

#[component]
pub fn ShowPasswordField(
    password: Signal<String>,
    autocomplete: &'static str,
    #[props(default)] hint: String,
    #[props(default)] label_end: Option<Element>,
    #[props(default)] is_box: bool,
) -> Element {
    let mut is_shown = use_signal(|| false);
    rsx! {
        div { class: "space-y-1.5",
            div { class: "flex items-center justify-between gap-3",
                label { r#for: "password", class: ROUND_LABEL, "Password" }
                if let Some(label_end) = label_end { {label_end} }
            }
            div { class: "relative",
                input {
                    id: "password",
                    name: "password",
                    r#type: if is_shown() { "text" } else { "password" },
                    autocomplete,
                    required: true,
                    class: if is_box { "{FIELD} pr-20" } else { "{ROUND_FIELD} pr-20" },
                    value: "{password}",
                    oninput: move |event| password.set(event.value()),
                }
                button {
                    r#type: "button",
                    aria_pressed: is_shown(),
                    class: "absolute inset-y-0 right-0 cursor-pointer rounded-r-full px-4 text-[0.9375rem] font-medium text-muted-foreground hover:text-foreground",
                    onclick: move |_| is_shown.toggle(),
                    if is_shown() { "Hide" } else { "Show" }
                }
            }
            if !hint.is_empty() {
                p { class: "pl-1 text-[0.9375rem] leading-6 text-muted-foreground", "{hint}" }
            }
        }
    }
}

#[component]
pub fn ShowTextField(
    #[props(into)] id: String,
    label: &'static str,
    value: Signal<String>,
    #[props(default)] placeholder: &'static str,
    #[props(default = "text")] input_mode: &'static str,
) -> Element {
    rsx! {
        div { class: "space-y-2",
            label { r#for: "{id}", class: "block text-sm font-semibold text-foreground", "{label}" }
            input {
                id: "{id}",
                name: "{id}",
                r#type: "text",
                inputmode: input_mode,
                autocapitalize: if input_mode == "url" { "none" },
                required: true,
                class: "{FIELD} placeholder:text-muted-foreground",
                placeholder,
                value: "{value}",
                oninput: move |event| value.set(event.value()),
            }
        }
    }
}
