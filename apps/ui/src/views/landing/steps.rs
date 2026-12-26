use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::landing::example::ExamplePart;
use crate::views::landing::example::ShowExamplePart;
use crate::views::landing::example::NOTE;

pub const STEPS_ID: &str = "how";

#[derive(Clone, Copy, PartialEq)]
struct Step {
    icon: IconName,
    title: &'static str,
    detail: &'static str,
    example: Option<ExamplePart>,
}

const EARLY_STEPS: [Step; 3] = [
    Step {
        icon: IconName::Globe,
        title: "Choose your market",
        detail: "Choose one country or more. kilat looks at the ads that run there each day.",
        example: None,
    },
    Step {
        icon: IconName::Clock,
        title: "See the ads that last",
        detail: "The ads that run the longest come first. A long run is a good sign.",
        example: None,
    },
    Step {
        icon: IconName::Bookmark,
        title: "Save and follow",
        detail: "Save the good ads on a board. Follow a shop, and see its new ads and products.",
        example: None,
    },
];

const OPEN_STEPS: [Step; 3] = [
    Step {
        icon: IconName::Clock,
        title: "See the ads that last",
        detail: "Choose your market. The ads that run the longest come first.",
        example: Some(ExamplePart::Ad),
    },
    Step {
        icon: IconName::Zap,
        title: "Get your own version",
        detail: "kilat writes a post about your product. You can change each word.",
        example: Some(ExamplePart::Post),
    },
    Step {
        icon: IconName::Calendar,
        title: "Say yes, and choose the time",
        detail: "Then post it from your phone. Nothing goes out before your yes.",
        example: Some(ExamplePart::Day),
    },
];

fn list_steps(is_writer_open: bool) -> (&'static str, [Step; 3]) {
    if is_writer_open {
        ("Three steps from their ad to your post", OPEN_STEPS)
    } else {
        ("Three steps to the ads that last", EARLY_STEPS)
    }
}

#[component]
pub fn ShowSteps(is_writer_open: bool) -> Element {
    let (title, steps) = list_steps(is_writer_open);
    rsx! {
        section { id: STEPS_ID, class: "flex scroll-mt-24 flex-col items-center gap-10",
            div { class: "flex max-w-2xl flex-col items-center gap-3 text-center",
                p { class: "text-sm font-semibold uppercase tracking-[0.14em] text-brand", "How it works" }
                h2 { class: "text-balance text-4xl font-semibold tracking-[-0.035em] text-foreground lg:text-5xl", "{title}" }
            }
            ol { class: "grid w-full gap-4 md:grid-cols-3",
                for (index, step) in steps.into_iter().enumerate() {
                    ShowStepCard { key: "{step.title}", number: index + 1, step }
                }
            }
            if is_writer_open {
                p { class: "text-sm text-muted-foreground md:hidden", {NOTE} }
            }
        }
    }
}

#[component]
fn ShowStepCard(number: usize, step: Step) -> Element {
    rsx! {
        li { class: "motion-lift relative flex flex-col gap-4 overflow-hidden rounded-2xl border border-border bg-card/60 p-6",
            span { class: "absolute right-5 top-4 text-5xl font-semibold tracking-[-0.05em] text-muted-foreground/15", "{number}" }
            span { class: "flex size-11 items-center justify-center rounded-xl bg-brand/15 text-brand",
                ShowIcon { name: step.icon, class: "size-5" }
            }
            h3 { class: "text-xl font-semibold tracking-[-0.02em] text-foreground", "{step.title}" }
            p { class: "text-[1.0625rem] leading-relaxed text-muted-foreground", "{step.detail}" }
            if let Some(part) = step.example {
                div { class: "md:hidden", ShowExamplePart { part } }
            }
        }
    }
}

#[cfg(test)]
#[path = "steps_tests.rs"]
mod tests;
