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
    let merged = tw_merge!("flex flex-col space-y-1.5 p-6", &*class);
    rsx! {
        div { class: "{merged}", {children} }
    }
}

#[component]
pub fn CardContent(#[props(default)] class: String, children: Element) -> Element {
    let merged = tw_merge!("p-6 pt-0", &*class);
    rsx! {
        div { class: "{merged}", {children} }
    }
}
