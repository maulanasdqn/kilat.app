use dioxus::prelude::*;

use crate::route::Route;
use crate::views::publish::review_turn::format_ready_line;

#[component]
pub fn ShowReadyLine(count: usize) -> Element {
    let Some((line, label)) = format_ready_line(count) else {
        return rsx! {};
    };
    rsx! {
        div { class: "flex min-h-14 items-center justify-between gap-4 rounded-lg bg-muted px-4",
            p { class: "text-base leading-6 text-foreground", "{line}" }
            Link { to: Route::Review {}, class: "inline-flex min-h-11 shrink-0 items-center text-base font-semibold text-foreground hover:underline", aria_label: "{label}. {line}", "{label}" }
        }
    }
}
