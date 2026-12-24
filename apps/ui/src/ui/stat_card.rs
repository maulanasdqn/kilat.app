use dioxus::prelude::*;

use crate::ui::card::ShowCard;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

#[component]
pub fn ShowStatCard(
    label: String,
    value: String,
    icon: IconName,
    #[props(default)] detail: String,
) -> Element {
    rsx! {
        ShowCard { class: "motion-lift p-4",
            div { class: "flex items-center gap-2 text-xs text-muted-foreground",
                ShowIcon { name: icon, class: "size-3.5" }
                "{label}"
            }
            p { class: "mt-3 text-2xl font-semibold tabular-nums tracking-tight text-foreground", "{value}" }
            if !detail.is_empty() {
                p { class: "mt-1 truncate text-xs text-muted-foreground", "{detail}" }
            }
        }
    }
}
