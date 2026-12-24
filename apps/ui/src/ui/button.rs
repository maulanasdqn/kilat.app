use dioxus::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, PartialEq, Default)]
pub enum ButtonVariant {
    #[default]
    Default,
    Outline,
}

impl ButtonVariant {
    fn as_class(&self) -> &'static str {
        match self {
            Self::Default => "bg-primary text-primary-foreground hover:bg-primary/85",
            Self::Outline => "border border-border bg-card/50 text-foreground hover:bg-muted",
        }
    }
}

#[derive(Clone, PartialEq, Default)]
pub enum ButtonSize {
    #[default]
    Default,
}

impl ButtonSize {
    fn as_class(&self) -> &'static str {
        match self {
            Self::Default => "h-10 px-4",
        }
    }
}

const BASE: &str = "motion-press inline-flex cursor-pointer items-center justify-center gap-2 \
    whitespace-nowrap rounded-md text-sm font-medium transition-[color,background-color,transform] \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:cursor-not-allowed disabled:opacity-50 disabled:active:scale-100";

#[component]
pub fn ShowButton(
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
