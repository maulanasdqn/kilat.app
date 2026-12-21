use dioxus::prelude::*;

use crate::ui::card::Card;
use crate::ui::card::CardContent;

#[component]
pub fn StatCard(label: String, value: String, #[props(default)] description: String) -> Element {
    rsx! {
        Card {
            CardContent { class: "p-6",
                p { class: "text-sm font-medium text-muted-foreground",
                    "{label}"
                }
                p { class: "text-2xl font-bold text-foreground mt-2",
                    "{value}"
                }
                if !description.is_empty() {
                    p { class: "text-xs text-muted-foreground mt-1",
                        "{description}"
                    }
                }
            }
        }
    }
}
