use dioxus::prelude::*;

pub const MAIN_PART: &str = "flex flex-col gap-3 short:sticky short:bottom-0 short:z-20 \
    short:-mx-4 short:border-t short:border-border short:bg-background short:px-4 short:py-3 \
    short:sm:mx-0 short:sm:px-0 flat:static flat:border-0 flat:py-0";

#[component]
pub fn ShowActionBar(
    #[props(default = "gap-3")] class: &'static str,
    children: Element,
) -> Element {
    rsx! {
        div { class: "sticky bottom-0 z-20 -mx-4 flex flex-col border-t border-border bg-background px-4 py-3 sm:mx-0 sm:px-0 short:contents {class}", {children} }
    }
}

#[component]
pub fn ShowMainPart(children: Element) -> Element {
    rsx! {
        div { class: MAIN_PART, {children} }
    }
}
