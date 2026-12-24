use dioxus::prelude::*;

use crate::api::session::use_session;

#[component]
pub fn ShowConfirmLater() -> Element {
    let waiting = use_session().person().filter(|person| !person.is_confirmed);
    let Some(person) = waiting else {
        return rsx! {};
    };
    rsx! {
        div { class: "rounded-lg border border-border p-4",
            p { class: "font-semibold text-foreground", "Confirm your email later" }
            p { class: "mt-1 text-sm leading-relaxed text-muted-foreground",
                "We sent a link to {person.email}. You need it to follow a shop that kilat does not know yet."
            }
        }
    }
}
