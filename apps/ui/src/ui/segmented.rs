use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub struct SegmentOption {
    pub value: String,
    pub label: String,
}

#[component]
pub fn ShowSegmented(
    options: Vec<SegmentOption>,
    selected: String,
    on_select: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "inline-flex items-center gap-1 rounded-md bg-muted/60 p-1 border border-border",
            for option in options {
                ShowSegmentButton {
                    key: "{option.value}",
                    is_selected: option.value == selected,
                    option,
                    on_select,
                }
            }
        }
    }
}

#[component]
fn ShowSegmentButton(
    option: SegmentOption,
    is_selected: bool,
    on_select: EventHandler<String>,
) -> Element {
    let state = if is_selected {
        "bg-card text-foreground shadow-sm motion-pop"
    } else {
        "text-muted-foreground hover:text-foreground"
    };
    let value = option.value.clone();
    rsx! {
        button {
            r#type: "button",
            class: "cursor-pointer rounded-md px-3 py-1.5 text-xs font-medium transition-all duration-200 active:scale-95 {state}",
            onclick: move |_| on_select.call(value.clone()),
            "{option.label}"
        }
    }
}
