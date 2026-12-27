use dioxus::prelude::*;

use crate::views::setup::check_fields::ShowFieldProblem;
use crate::views::setup::setup_words::BrandField;

const LINE: &str =
    "flex w-full cursor-pointer flex-col items-start gap-1 py-4 text-left outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckLine {
    Name,
    Sell,
    Words,
    Buyers,
    Voice,
}

impl BrandField {
    pub fn line(self) -> Option<CheckLine> {
        match self {
            Self::Name => Some(CheckLine::Name),
            Self::Offer | Self::Types => Some(CheckLine::Sell),
            Self::Words => Some(CheckLine::Words),
            Self::Country => None,
        }
    }
}

#[component]
pub fn ShowCheckLine(
    label: &'static str,
    value: String,
    #[props(default)] detail: String,
    #[props(default = "We did not find this")] empty: &'static str,
    #[props(default)] problem: Option<BrandField>,
    #[props(default)] is_open: bool,
    on_open: EventHandler<()>,
    #[props(default)] children: Element,
) -> Element {
    if is_open {
        return rsx! {
            div { class: "flex flex-col gap-5 border-b border-border py-5", {children} }
        };
    }
    let id = problem.map(BrandField::id).unwrap_or_default();
    rsx! {
        div { class: "border-b border-border",
            button { r#type: "button", id, class: LINE, aria_expanded: false, onclick: move |_| on_open.call(()),
                span { class: "text-[0.9375rem] leading-5 text-muted-foreground", "{label}" }
                if value.is_empty() {
                    span { class: "text-[1.0625rem] leading-6 text-warning", "{empty}" }
                } else {
                    span { class: "line-clamp-2 text-[1.0625rem] leading-6 text-foreground first-letter:uppercase", "{value}" }
                }
                if !detail.is_empty() {
                    span { class: "text-[0.9375rem] leading-5 text-muted-foreground", "{detail}" }
                }
            }
            if problem.is_some() {
                div { class: "pb-4", ShowFieldProblem { id: "line-problem", problem } }
            }
        }
    }
}
