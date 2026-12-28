use dioxus::prelude::*;

#[component]
pub fn ShowPersonMark(email: String) -> Element {
    rsx! {
        span { class: "grid size-6 shrink-0 place-items-center rounded-full bg-foreground/20 text-xs font-bold uppercase text-foreground", title: "{email}",
            span { aria_hidden: true, {email.get(..1).unwrap_or_default()} }
            span { class: "sr-only normal-case", "{email}" }
        }
    }
}
