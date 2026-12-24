use dioxus::prelude::*;

#[component]
pub fn ShowPageHeader(
    title: String,
    #[props(default)] description: String,
    #[props(default)] children: Element,
) -> Element {
    rsx! {
        div { class: "flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between animate-in fade-in duration-300",
            div {
                h1 { class: "text-2xl font-semibold tracking-tight text-foreground", "{title}" }
                if !description.is_empty() {
                    p { class: "mt-1 text-sm text-muted-foreground", "{description}" }
                }
            }
            div { class: "flex items-center gap-2", {children} }
        }
    }
}
