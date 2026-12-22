use dioxus::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, PartialEq, Default)]
pub enum ButtonVariant {
    #[default]
    Default,
    Secondary,
    Destructive,
    Ghost,
    Outline,
}

impl ButtonVariant {
    fn as_class(&self) -> &'static str {
        match self {
            Self::Default => "bg-primary text-primary-foreground hover:bg-primary/85",
            Self::Secondary => "bg-secondary text-secondary-foreground hover:bg-secondary/80",
            Self::Destructive => {
                "bg-destructive text-destructive-foreground hover:bg-destructive/90"
            }
            Self::Ghost => "text-muted-foreground hover:bg-muted hover:text-foreground",
            Self::Outline => "border border-border bg-card/50 text-foreground hover:bg-muted",
        }
    }
}

#[derive(Clone, PartialEq, Default)]
pub enum ButtonSize {
    #[default]
    Default,
    Small,
    Large,
}

impl ButtonSize {
    fn as_class(&self) -> &'static str {
        match self {
            Self::Default => "h-10 px-4",
            Self::Small => "h-8 px-3 text-xs",
            Self::Large => "h-11 px-6",
        }
    }
}

const BASE: &str = "inline-flex items-center justify-center gap-2 whitespace-nowrap \
    rounded-md text-sm font-medium transition-colors \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:opacity-50";

#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(default)] disabled: bool,
    #[props(default)] class: String,
    #[props(default)] onclick: EventHandler<MouseEvent>,
    children: Element,
) -> Element {
    let merged = tw_merge!(BASE, variant.as_class(), size.as_class(), &*class);
    rsx! {
        button {
            class: "{merged}",
            disabled,
            onclick: move |event| onclick.call(event),
            {children}
        }
    }
}
