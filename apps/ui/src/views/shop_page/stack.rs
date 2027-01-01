use dioxus::prelude::*;

use super::carousel::ShowPanelTitle;
use super::carousel::PANEL;
use crate::api::shop_figures::SiteStack;
use crate::ui::icon::IconName;
use crate::views::format::format_count;

const NOTE: &str = "text-[0.9375rem] leading-6 text-muted-foreground";
const PIXEL_CHIP: &str = "inline-flex h-7 items-center rounded-md border border-border px-2.5 \
    text-[0.9375rem] font-medium text-foreground";

fn find_first_letter(name: &str) -> String {
    name.chars()
        .next()
        .map(|letter| letter.to_uppercase().to_string())
        .unwrap_or_default()
}

fn count_items(items: &[String]) -> String {
    format_count(i64::try_from(items.len()).unwrap_or_default())
}

#[component]
pub fn ShowShopStack(stack: Option<SiteStack>) -> Element {
    let Some(stack) = stack else {
        return rsx! {
            aside { class: PANEL, aria_label: "Apps",
                ShowPanelTitle { icon: IconName::Zap, title: "Apps" }
                p { class: NOTE, "kilat reads the apps and pixels of this shop on its next visit" }
            }
        };
    };
    rsx! {
        aside { class: PANEL, aria_label: "Apps",
            ShowPanelTitle { icon: IconName::Zap, title: "Apps", count: count_items(&stack.apps) }
            if stack.apps.is_empty() {
                p { class: NOTE, "kilat found no app on the home page" }
            } else {
                ul { class: "flex max-h-80 flex-col overflow-y-auto pr-1",
                    for app in stack.apps.clone() {
                        li { key: "{app}", class: "flex h-9 items-center gap-2.5 border-b border-border/60 last:border-b-0",
                            span { class: "grid size-6 shrink-0 place-items-center rounded-md bg-muted text-[0.6875rem] font-semibold text-foreground", "{find_first_letter(&app)}" }
                            span { class: "truncate text-[0.9375rem] text-foreground", "{app}" }
                        }
                    }
                }
            }
            div { class: "flex flex-col gap-2 border-t border-border pt-3",
                ShowPanelTitle { icon: IconName::Activity, title: "Pixels", count: count_items(&stack.pixels) }
                if stack.pixels.is_empty() {
                    p { class: NOTE, "kilat found no ad pixel on the home page" }
                } else {
                    div { class: "flex flex-wrap gap-1.5",
                        for pixel in stack.pixels.clone() {
                            span { key: "{pixel}", class: PIXEL_CHIP, "{pixel}" }
                        }
                    }
                }
            }
        }
    }
}
