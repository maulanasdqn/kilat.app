use dioxus::prelude::*;

use crate::api::project_types::PartColor;
use crate::api::project_types::PartDraft;
use crate::api::project_types::ProjectLabel;
use crate::views::projects::words::get_color_words;

#[derive(Clone, Copy, PartialEq)]
pub struct PartWords {
    pub name: Signal<String>,
    pub color: Signal<PartColor>,
}

impl PartWords {
    pub fn build_draft(self) -> PartDraft {
        PartDraft {
            name: (self.name)(),
            color: (self.color)(),
        }
    }
}

pub fn use_part_words(old: Option<(String, PartColor)>, first: PartColor) -> PartWords {
    let (name, color) = old.unwrap_or((String::new(), first));
    PartWords {
        name: use_signal(|| name),
        color: use_signal(|| color),
    }
}

#[component]
pub fn ShowDot(color: PartColor, #[props(default = "size-2.5")] class: &'static str) -> Element {
    let (_, look) = get_color_words(color);
    rsx! {
        span { class: "shrink-0 rounded-full {look} {class}", aria_hidden: true }
    }
}

#[component]
pub fn ShowLabels(labels: Vec<ProjectLabel>) -> Element {
    rsx! {
        for label in labels {
            span { key: "{label.id}", class: "inline-flex min-h-7 max-w-full items-center gap-2 rounded-md bg-foreground/10 px-2 text-sm font-medium text-foreground/85",
                ShowDot { color: label.color, class: "size-2" }
                span { class: "truncate", "{label.name}" }
            }
        }
    }
}

#[component]
pub fn ShowColorField(
    group: &'static str,
    colors: Vec<PartColor>,
    color: Signal<PartColor>,
) -> Element {
    rsx! {
        fieldset { class: "flex flex-wrap gap-2",
            legend { class: "sr-only", "Color" }
            for choice in colors {
                ShowColorChoice { key: "{get_color_words(choice).0}", group, choice, color }
            }
        }
    }
}

#[component]
fn ShowColorChoice(group: &'static str, choice: PartColor, color: Signal<PartColor>) -> Element {
    let is_chosen = color() == choice;
    let look = if is_chosen {
        "border-foreground"
    } else {
        "border-transparent"
    };
    rsx! {
        label { class: "relative grid size-11 cursor-pointer place-items-center rounded-full border-2 focus-within:ring-2 focus-within:ring-ring {look}",
            input { class: "sr-only", r#type: "radio", name: group, aria_label: get_color_words(choice).0, checked: is_chosen, onchange: move |_| color.set(choice) }
            ShowDot { color: choice, class: "size-7" }
        }
    }
}
