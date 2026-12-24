use dioxus::prelude::*;

#[component]
pub fn ShowSwitch(is_on: bool, on_toggle: EventHandler<bool>) -> Element {
    let track = if is_on {
        "bg-foreground border-foreground"
    } else {
        "bg-muted border-border"
    };
    let knob = if is_on {
        "translate-x-[18px] bg-background"
    } else {
        "translate-x-[3px] bg-muted-foreground"
    };
    rsx! {
        button {
            r#type: "button",
            role: "switch",
            aria_checked: "{is_on}",
            class: "relative inline-flex h-5 w-9 shrink-0 items-center rounded-full border transition-colors duration-150 {track}",
            onclick: move |_| on_toggle.call(!is_on),
            span { class: "inline-block size-3.5 rounded-full transition-transform duration-150 {knob}" }
        }
    }
}
