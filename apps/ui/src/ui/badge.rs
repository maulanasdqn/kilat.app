use dioxus::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, PartialEq, Default)]
pub enum BadgeVariant {
    #[default]
    Default,
    Success,
    Warning,
    Destructive,
    Secondary,
}

impl BadgeVariant {
    fn as_class(&self) -> &'static str {
        match self {
            Self::Default => "bg-primary/10 text-primary border-primary/20",
            Self::Success => "bg-success/10 text-success border-success/20",
            Self::Warning => "bg-warning/10 text-warning border-warning/20",
            Self::Destructive => "bg-destructive/10 text-destructive border-destructive/20",
            Self::Secondary => "bg-secondary text-secondary-foreground border-secondary",
        }
    }
}

const BASE: &str = "inline-flex items-center rounded-full border \
    px-2.5 py-0.5 text-xs font-semibold transition-colors";

#[component]
pub fn Badge(
    #[props(default)] variant: BadgeVariant,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let merged = tw_merge!(BASE, variant.as_class(), &*class);
    rsx! {
        div { class: "{merged}", {children} }
    }
}
