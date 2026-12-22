use dioxus::prelude::*;
use tw_merge::tw_merge;

const BASE: &str = "rounded-lg border border-border bg-card text-card-foreground";

#[component]
pub fn Card(#[props(default)] class: String, children: Element) -> Element {
    let merged = tw_merge!(BASE, &*class);
    rsx! {
        div { class: "{merged}", {children} }
    }
}

#[component]
pub fn CardHeader(#[props(default)] class: String, children: Element) -> Element {
    let merged = tw_merge!("flex items-center justify-between gap-3 p-5", &*class);
    rsx! {
        div { class: "{merged}", {children} }
    }
}

#[component]
pub fn CardContent(#[props(default)] class: String, children: Element) -> Element {
    let merged = tw_merge!("p-5 pt-0", &*class);
    rsx! {
        div { class: "{merged}", {children} }
    }
}
