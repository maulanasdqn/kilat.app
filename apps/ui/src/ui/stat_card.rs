use dioxus::prelude::*;

use crate::ui::card::Card;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;

#[component]
pub fn StatCard(
    label: String,
    value: String,
    icon: IconName,
    #[props(default)] detail: String,
) -> Element {
    rsx! {
        Card { class: "motion-lift p-4",
            div { class: "flex items-center gap-2 text-xs text-muted-foreground",
                Icon { name: icon, class: "size-3.5" }
                "{label}"
            }
            p { class: "mt-3 text-2xl font-semibold tabular-nums tracking-tight text-foreground", "{value}" }
            if !detail.is_empty() {
                p { class: "mt-1 truncate text-xs text-muted-foreground", "{detail}" }
            }
        }
    }
}
