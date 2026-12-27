use dioxus::prelude::*;

use crate::api::brand_types::BrandFacts;
use crate::api::brand_types::FactLink;
use crate::views::account::fields::FIELD;
use crate::views::setup::draft_save::DraftSave;

const PROMISE: &str = "This is a promise about health or money. Add a link that shows it";
const WAITS: &str = "Your posts do not use it before that";

impl BrandFacts {
    pub fn find_link(&self, fact: &str) -> String {
        let mut links = self.links.iter();
        let found = links.find(|row| row.fact == fact);
        found.map(|row| row.link.clone()).unwrap_or_default()
    }

    pub fn set_link(&mut self, fact: &str, link: String) {
        self.links.retain(|row| row.fact != fact);
        if !link.trim().is_empty() {
            self.links.push(FactLink {
                fact: fact.to_string(),
                link,
            });
        }
    }
}

#[component]
pub fn ShowFactProof(fact: String, open_facts: Vec<String>, save: DraftSave) -> Element {
    let Some(place) = open_facts.iter().position(|open| *open == fact) else {
        return rsx! {};
    };
    let id = format!("proof-{place}");
    let link = save.draft.read().facts.find_link(&fact);
    let key = fact.clone();
    rsx! {
        div { class: "flex flex-col gap-2 rounded-lg bg-muted p-4",
            label { r#for: "{id}", class: "flex flex-col text-[0.9375rem] leading-6",
                span { class: "font-semibold text-foreground", "{PROMISE}" }
                span { class: "text-foreground/85", "{WAITS}" }
            }
            input { id: "{id}", name: "{id}", r#type: "text", inputmode: "url", autocapitalize: "none", class: "{FIELD} placeholder:text-muted-foreground", aria_label: "Link that shows: {fact}", placeholder: "https://", value: "{link}",
                oninput: move |event| save.update(|draft| draft.facts.set_link(&key, event.value()))
            }
        }
    }
}

#[cfg(test)]
#[path = "fact_proof_tests.rs"]
mod tests;
