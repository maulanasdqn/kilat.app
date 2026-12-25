use dioxus::prelude::*;

use crate::api::credit_types::AskedIdea;

#[component]
pub fn ShowTeamIdea(asked: Option<AskedIdea>) -> Element {
    let Some(asked) = asked else {
        return rsx! {};
    };
    rsx! {
        div { class: "flex flex-col gap-1 rounded-lg bg-muted p-4",
            p { class: "break-words text-[0.9375rem] leading-6 text-muted-foreground", "{asked.email} wants to write this post" }
            p { class: "break-words text-lg font-bold leading-7 text-foreground", "“{asked.idea}”" }
        }
    }
}
