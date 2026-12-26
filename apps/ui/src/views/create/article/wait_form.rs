use dioxus::prelude::*;

const LINES: [&str; 3] = ["w-full", "w-11/12", "w-2/3"];
const PARTS: usize = 2;

#[component]
pub fn ShowWaitForm() -> Element {
    rsx! {
        div { class: "flex flex-col gap-6 rounded-lg border border-border p-5", aria_hidden: true,
            div { class: "skeleton h-44 w-full rounded-md" }
            div { class: "skeleton h-7 w-3/4 rounded" }
            for part in 0..PARTS {
                div { key: "{part}", class: "flex flex-col gap-3",
                    div { class: "skeleton h-5 w-1/2 rounded" }
                    for width in LINES {
                        div { class: "skeleton h-3.5 {width} rounded" }
                    }
                }
            }
        }
    }
}
