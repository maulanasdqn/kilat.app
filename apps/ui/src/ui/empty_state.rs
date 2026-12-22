use dioxus::prelude::*;

use crate::ui::icon::Icon;
use crate::ui::icon::IconName;

#[component]
pub fn EmptyState(icon: IconName, title: String, description: String) -> Element {
    rsx! {
        div { class: "flex flex-col items-center justify-center gap-3 py-16 text-center",
            div { class: "grid size-12 place-items-center rounded-lg bg-muted text-muted-foreground",
                Icon { name: icon, class: "size-6" }
            }
            p { class: "text-sm font-medium text-foreground", "{title}" }
            p { class: "max-w-xs text-xs text-muted-foreground", "{description}" }
        }
    }
}
