use dioxus::prelude::*;

const CUP: Asset = asset!("/pictures/coffee-cup.jpg");
const BEANS: Asset = asset!("/pictures/coffee-beans.jpg");
pub const NOTE: &str = "Example with invented brands";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExamplePart {
    Ad,
    Post,
    Day,
}

#[component]
pub fn ShowExampleRow() -> Element {
    rsx! {
        div { class: "mx-auto hidden w-full max-w-5xl flex-col items-center gap-4 md:flex",
            div { class: "grid w-full grid-cols-3 gap-5 text-left",
                for part in [ExamplePart::Ad, ExamplePart::Post, ExamplePart::Day] {
                    ShowExamplePart { part }
                }
            }
            p { class: "text-sm text-muted-foreground", {NOTE} }
        }
    }
}

#[component]
pub fn ShowExamplePart(part: ExamplePart) -> Element {
    match part {
        ExamplePart::Ad => rsx! {
            ShowExampleCard { picture: CUP, card: "bg-[#f4f4f4]", label_color: "text-[#555555]", label: "Harbor Roast, live 94 days", line: "Your coffee is six months old" }
        },
        ExamplePart::Post => rsx! {
            ShowExampleCard { picture: BEANS, card: "bg-[#f2c230]", label_color: "text-[#3d3000]", label: "Northbeam Coffee, your version", line: "Roasted Monday. In your cup on Thursday." }
        },
        ExamplePart::Day => rsx! {
            ShowExampleCard { picture: BEANS, card: "bg-[#1f1f1f]", label_color: "text-[#d9d9d9]", label: "Instagram and Facebook", line: "Friday, 9:00 AM", line_color: "text-[#f4f4f4]" }
        },
    }
}

#[component]
fn ShowExampleCard(
    picture: Asset,
    card: &'static str,
    label: &'static str,
    label_color: &'static str,
    line: &'static str,
    #[props(default = "text-[#141414]")] line_color: &'static str,
) -> Element {
    rsx! {
        div { class: "flex w-full flex-col overflow-hidden rounded-xl {card}",
            img { src: picture, alt: "", width: "720", height: "480", class: "h-44 w-full object-cover lg:h-56" }
            div { class: "flex flex-col gap-1 p-4",
                span { class: "text-[0.9375rem] font-medium leading-[1.375rem] {label_color}", "{label}" }
                span { class: "text-xl font-bold leading-7 {line_color}", "{line}" }
            }
        }
    }
}
