use dioxus::prelude::*;

pub const PASSWORD_HINT: &str = "At least 10 characters. Any characters are fine.";
pub const FIELD: &str =
    "h-12 w-full rounded-lg border border-muted-foreground/60 bg-card px-4 text-base \
    text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

#[component]
pub fn ShowEmailField(email: Signal<String>) -> Element {
    rsx! {
        div { class: "space-y-2",
            label { r#for: "email", class: "block text-sm font-semibold text-foreground", "Email" }
            input {
                id: "email",
                name: "email",
                r#type: "email",
                autocomplete: "email",
                required: true,
                class: FIELD,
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
) -> Element {
    let mut is_shown = use_signal(|| false);
    let field_type = if is_shown() { "text" } else { "password" };
    rsx! {
        div { class: "space-y-2",
            label { r#for: "password", class: "block text-sm font-semibold text-foreground", "Password" }
            div { class: "relative",
                input {
                    id: "password",
                    name: "password",
                    r#type: field_type,
                    autocomplete,
                    required: true,
                    class: "{FIELD} pr-20",
                    value: "{password}",
                    oninput: move |event| password.set(event.value()),
                }
                button {
                    r#type: "button",
                    aria_pressed: is_shown(),
                    class: "absolute inset-y-0 right-0 cursor-pointer px-4 text-sm font-semibold text-foreground",
                    onclick: move |_| is_shown.toggle(),
                    if is_shown() { "Hide" } else { "Show" }
                }
            }
            if !hint.is_empty() {
                p { class: "text-sm text-muted-foreground", "{hint}" }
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
