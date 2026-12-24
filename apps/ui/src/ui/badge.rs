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
            Self::Default => "border-border text-foreground",
            Self::Success => "border-border text-success",
            Self::Warning => "border-border text-warning",
            Self::Destructive => "border-border text-destructive",
            Self::Secondary => "border-border text-muted-foreground",
        }
    }
}

const BASE: &str = "inline-flex items-center gap-1.5 rounded-md border \
    px-2 py-0.5 text-xs font-medium transition-colors";

#[component]
pub fn ShowBadge(
    #[props(default)] variant: BadgeVariant,
    #[props(default)] class: String,
    #[props(default)] has_dot: bool,
    #[props(default)] is_pulsing: bool,
    children: Element,
) -> Element {
    let merged = tw_merge!(BASE, variant.as_class(), &*class);
    let pulse = if is_pulsing { "animate-pulse" } else { "" };
    rsx! {
        span { class: "{merged}",
            if has_dot {
                span { class: "size-1.5 rounded-full bg-current {pulse}" }
            }
            {children}
        }
    }
}
