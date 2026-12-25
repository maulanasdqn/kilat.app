use dioxus::prelude::*;

const CUP: Asset = asset!("/pictures/coffee-cup.jpg");
const BEANS: Asset = asset!("/pictures/coffee-beans.jpg");
const NOTE: &str = "Example with invented brands";

#[derive(Clone, Copy, PartialEq)]
struct Example {
    label: &'static str,
    line: &'static str,
    title: &'static str,
    detail: &'static str,
    is_ours: bool,
}

const FIRST_AD: Example = Example {
    label: "Harbor Roast, ad",
    line: "Your coffee is six months old",
    title: "Their ad has run for 94 days",
    detail: "The ads that run the longest come first.",
    is_ours: false,
};

const SECOND_AD: Example = Example {
    label: "Northbeam Coffee, ad",
    line: "Roasted Monday. In your cup on Thursday.",
    title: "This one is new, 3 days",
    detail: "Follow a shop, and see its new ads and products.",
    is_ours: false,
};

const OWN_POST: Example = Example {
    label: "Northbeam Coffee, your version",
    line: "Roasted Monday. In your cup on Thursday.",
    title: "Your version, about your product",
    detail: "New words, your pictures, and a source for each claim.",
    is_ours: true,
};

fn list_examples(is_writer_open: bool) -> [(Example, Asset); 2] {
    let second = if is_writer_open { OWN_POST } else { SECOND_AD };
    [(FIRST_AD, CUP), (second, BEANS)]
}

#[component]
pub fn ShowExamplePair(is_writer_open: bool) -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "grid grid-cols-2 gap-5",
                for (example, picture) in list_examples(is_writer_open) {
                    ShowExampleCard { key: "{example.label}", example, picture, is_tall: true }
                }
            }
            p { class: "text-[0.9375rem] text-muted-foreground", {NOTE} }
        }
    }
}

#[component]
pub fn ShowExampleSteps(is_writer_open: bool) -> Element {
    let title = if is_writer_open {
        "From their ad to your post"
    } else {
        "What you see in kilat"
    };
    rsx! {
        section { class: "flex flex-col gap-8 lg:hidden",
            h2 { class: "text-[1.75rem] font-bold leading-[2.125rem] tracking-[-0.02em] text-foreground", "{title}" }
            for (example, picture) in list_examples(is_writer_open) {
                div { key: "{example.label}", class: "flex flex-col gap-4",
                    ShowExampleCard { example, picture, is_tall: false }
                    ShowStepWords { title: example.title, detail: example.detail }
                }
            }
            if is_writer_open {
                div { class: "flex flex-col gap-4",
                    div { class: "flex items-center gap-4 rounded-lg bg-muted p-4",
                        img { src: BEANS, alt: "", width: "64", height: "64", class: "size-16 rounded-lg object-cover" }
                        div { class: "flex flex-col gap-1",
                            p { class: "text-[1.0625rem] font-semibold leading-6 text-foreground", "Friday, 9:00 AM" }
                            p { class: "text-base leading-6 text-foreground/80", "Instagram and Facebook" }
                        }
                    }
                    ShowStepWords { title: "You say yes, and you choose the time", detail: "Then post it from your phone. The words and the picture are ready." }
                }
            }
            p { class: "text-[0.9375rem] text-muted-foreground", {NOTE} }
        }
    }
}

#[component]
fn ShowStepWords(title: &'static str, detail: &'static str) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            h3 { class: "text-lg font-semibold text-foreground", "{title}" }
            p { class: "text-[1.0625rem] leading-[1.625rem] text-muted-foreground", "{detail}" }
        }
    }
}

#[component]
fn ShowExampleCard(example: Example, picture: Asset, is_tall: bool) -> Element {
    let (card, label) = if example.is_ours {
        ("bg-[#f2c230]", "text-[#3d3000]")
    } else {
        ("bg-[#f4f4f4]", "text-[#555555]")
    };
    let height = if is_tall { "h-72" } else { "h-50" };
    rsx! {
        div { class: "flex w-full flex-col overflow-hidden rounded-lg {card}",
            img { src: picture, alt: "", width: "720", height: "480", class: "{height} w-full object-cover" }
            div { class: "flex flex-col gap-1 p-4",
                span { class: "text-[0.9375rem] font-medium leading-[1.375rem] {label}", "{example.label}" }
                span { class: "text-xl font-bold leading-7 text-[#141414]", "{example.line}" }
            }
        }
    }
}
