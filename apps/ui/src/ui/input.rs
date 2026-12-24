use dioxus::prelude::*;
use tw_merge::tw_merge;

const BASE: &str = "flex h-10 w-full rounded-md border border-input \
    bg-background/60 px-3 py-2 text-sm text-foreground transition-colors \
    ring-offset-background placeholder:text-muted-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:cursor-not-allowed disabled:opacity-50";

#[component]
pub fn ShowInput(
    #[props(default)] class: String,
    #[props(default)] placeholder: String,
    #[props(default)] value: String,
    #[props(default)] disabled: bool,
    #[props(default)] input_type: String,
    #[props(default)] oninput: EventHandler<FormEvent>,
) -> Element {
    let merged = tw_merge!(BASE, &*class);
    let field_type = if input_type.is_empty() {
        "text".to_string()
    } else {
        input_type
    };
    rsx! {
        input {
            class: "{merged}",
            r#type: "{field_type}",
            placeholder: "{placeholder}",
            value: "{value}",
            disabled,
            oninput: move |event| oninput.call(event),
        }
    }
}
