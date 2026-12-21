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
            Self::Default => "bg-primary text-primary-foreground hover:bg-primary/90",
            Self::Secondary => "bg-secondary text-secondary-foreground hover:bg-secondary/80",
            Self::Destructive => {
                "bg-destructive text-destructive-foreground hover:bg-destructive/90"
            }
            Self::Ghost => "hover:bg-accent hover:text-accent-foreground",
            Self::Outline => "border border-input bg-background hover:bg-accent",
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
            Self::Default => "h-10 px-4 py-2",
            Self::Small => "h-9 rounded-md px-3 text-xs",
            Self::Large => "h-11 rounded-md px-8",
        }
    }
}

const BASE: &str = "inline-flex items-center justify-center whitespace-nowrap \
    rounded-md text-sm font-medium transition-colors \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:opacity-50";

#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(default)] disabled: bool,
    #[props(default)] class: String,
    onclick: EventHandler<MouseEvent>,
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
