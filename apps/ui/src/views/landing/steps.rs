use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

pub const STEPS_ID: &str = "how";

#[derive(Clone, Copy, PartialEq)]
struct Step {
    icon: IconName,
    title: &'static str,
    detail: &'static str,
}

const MARKET_STEP: Step = Step {
    icon: IconName::Globe,
    title: "Choose your market",
    detail: "Choose one country or more. kilat looks at the ads that run there each day.",
};
const LAST_STEP: Step = Step {
    icon: IconName::Clock,
    title: "See the ads that last",
    detail: "The ads that run the longest come first. A long run is a good sign.",
};
const SAVE_STEP: Step = Step {
    icon: IconName::Bookmark,
    title: "Save and follow",
    detail: "Save the good ads on a board. Follow a shop, and see its new ads and products.",
};
const POST_STEP: Step = Step {
    icon: IconName::Zap,
    title: "Post your own version",
    detail: "kilat writes a post about your product. Nothing goes out before your yes.",
};

fn list_steps(is_writer_open: bool) -> [Step; 3] {
    let last = if is_writer_open { POST_STEP } else { SAVE_STEP };
    [MARKET_STEP, LAST_STEP, last]
}

#[component]
pub fn ShowSteps(is_writer_open: bool) -> Element {
    rsx! {
        section { id: STEPS_ID, class: "flex scroll-mt-24 flex-col items-center gap-10",
            div { class: "flex max-w-2xl flex-col items-center gap-3 text-center",
                p { class: "text-sm font-semibold uppercase tracking-[0.14em] text-brand", "How it works" }
                h2 { class: "text-balance text-4xl font-semibold tracking-[-0.035em] text-foreground lg:text-5xl", "Three steps to the ads that work" }
            }
            ol { class: "grid w-full gap-4 md:grid-cols-3",
                for (index, step) in list_steps(is_writer_open).into_iter().enumerate() {
                    ShowStepCard { key: "{step.title}", number: index + 1, step }
                }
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
        }
    }
}
