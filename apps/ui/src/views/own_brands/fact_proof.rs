use dioxus::prelude::*;

use crate::api::brand_types::BrandFacts;
use crate::api::brand_types::FactLink;
use crate::views::account::fields::FIELD;
use crate::views::setup::draft_save::DraftSave;

const PROMISE: &str = "This is a promise about health or money. Add a link that shows it";
const WAITS: &str = "Your posts do not use it before that";
const BAD_LINK: &str = "Write the full address of a page, such as example.com/study";
const LONGEST_LINK: usize = 490;

pub fn is_web_link(link: &str) -> bool {
    let link = link.trim();
    let has_web_start = link.starts_with("https://") || link.starts_with("http://");
    let has_other_start = link.contains("://") && !has_web_start;
    let is_address = link.contains('.') && !link.contains(char::is_whitespace);
    is_address && !has_other_start && link.len() <= LONGEST_LINK
}

pub fn build_proof_id(place: usize) -> String {
    format!("proof-{place}")
}

impl BrandFacts {
    pub fn find_link(&self, fact: &str) -> String {
        let mut links = self.links.iter();
        let found = links.find(|row| row.fact == fact);
        found.map(|row| row.link.clone()).unwrap_or_default()
    }

    pub fn find_bad_link(&self, open_facts: &[String]) -> Option<usize> {
        open_facts.iter().position(|fact| {
            let link = self.find_link(fact);
            !link.is_empty() && !is_web_link(&link)
        })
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
pub fn ShowFactProof(
    fact: String,
    open_facts: Vec<String>,
    save: DraftSave,
    bad: Signal<Option<usize>>,
) -> Element {
    let Some(place) = open_facts.iter().position(|open| *open == fact) else {
        return rsx! {};
    };
    let id = build_proof_id(place);
    let is_bad = bad() == Some(place);
    let error_id = is_bad.then(|| format!("{id}-error"));
    let link = save.draft.read().facts.find_link(&fact);
    let key = fact.clone();
    rsx! {
        div { class: "flex flex-col gap-2 rounded-lg bg-muted p-4",
            label { r#for: "{id}", class: "flex flex-col text-[0.9375rem] leading-6",
                span { class: "font-semibold text-foreground", "{PROMISE}" }
                span { class: "text-foreground/85", "{WAITS}" }
            }
            input { id: "{id}", name: "{id}", r#type: "text", inputmode: "url", autocapitalize: "none", class: "{FIELD} placeholder:text-muted-foreground", aria_label: "Link that shows: {fact}", placeholder: "https://", value: "{link}", aria_invalid: is_bad, aria_describedby: error_id,
                oninput: move |event| {
                    bad.set(None);
                    save.update(|draft| draft.facts.set_link(&key, event.value()));
                }
            }
            if is_bad {
                p { id: "{id}-error", class: "text-[0.9375rem] leading-6 text-destructive", "{BAD_LINK}" }
            }
        }
    }
}

#[cfg(test)]
#[path = "fact_proof_tests.rs"]
mod tests;
