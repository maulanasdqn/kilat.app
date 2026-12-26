use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::landing::landing_words::LandingWords;

pub const SOURCES_ID: &str = "sources";
const SOURCES: &str = "The ads come from the public ad libraries of Meta and Google. The products come from public shop pages. You can look in the United States, Canada, the European Union, the United Kingdom, Australia, New Zealand and Indonesia.";

#[component]
pub fn ShowFacts(words: LandingWords) -> Element {
    rsx! {
        section { id: SOURCES_ID, class: "flex scroll-mt-24 flex-col items-center gap-10",
            div { class: "flex max-w-2xl flex-col items-center gap-3 text-center",
                p { class: "text-sm font-semibold uppercase tracking-[0.14em] text-brand", "Sources" }
                h2 { class: "text-balance text-4xl font-semibold tracking-[-0.035em] text-foreground lg:text-5xl", "Public data, read with care" }
            }
            div { class: "grid w-full gap-4 md:grid-cols-2",
                ShowFact { icon: IconName::Globe, title: "Where it comes from", detail: SOURCES }
                ShowFact { icon: IconName::CircleAlert, title: "What we do not do", detail: words.limits }
            }
        }
    }
}

#[component]
fn ShowFact(icon: IconName, title: &'static str, detail: &'static str) -> Element {
    rsx! {
        div { class: "flex flex-col gap-4 rounded-2xl border border-border bg-card/60 p-7",
            span { class: "flex size-11 items-center justify-center rounded-xl bg-muted text-foreground",
                ShowIcon { name: icon, class: "size-5" }
            }
            h3 { class: "text-xl font-semibold tracking-[-0.02em] text-foreground", "{title}" }
            p { class: "text-[1.0625rem] leading-relaxed text-muted-foreground", "{detail}" }
        }
    }
}
