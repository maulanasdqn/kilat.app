use dioxus::prelude::*;

use crate::views::landing::landing_words::LandingWords;

const SOURCES: &str = "The ads come from the public ad libraries of Meta and Google. The products come from public shop pages. You can look in the United States, Canada, the European Union, the United Kingdom, Australia, New Zealand and Indonesia.";

#[component]
pub fn ShowFacts(words: LandingWords) -> Element {
    rsx! {
        div { class: "flex flex-col gap-16",
            ShowFact { title: "Where it comes from", detail: SOURCES }
            ShowFact { title: "What we do not do", detail: words.limits }
        }
    }
}

#[component]
fn ShowFact(title: &'static str, detail: &'static str) -> Element {
    rsx! {
        section { class: "grid gap-4 lg:grid-cols-[1fr_2fr] lg:gap-10",
            h2 { class: "text-[1.75rem] font-bold leading-[2.125rem] tracking-[-0.02em] text-foreground lg:text-4xl lg:leading-[2.75rem]", "{title}" }
            p { class: "text-[1.0625rem] leading-[1.625rem] text-foreground/80 lg:text-xl lg:leading-8", "{detail}" }
        }
    }
}
