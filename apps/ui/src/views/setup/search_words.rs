use dioxus::prelude::*;

use crate::views::setup::check_fields::ShowFieldProblem;
use crate::views::setup::check_fields::LABEL;
use crate::views::setup::draft_save::DraftSave;
use crate::views::setup::product_types::ShowChip;
use crate::views::setup::product_types::ShowOwnType;
use crate::views::setup::setup_words::set_choice;
use crate::views::setup::setup_words::BrandField;
use crate::views::setup::setup_words::MAX_TYPES;

#[component]
pub fn ShowSearchWords(save: DraftSave, problem: Option<BrandField>) -> Element {
    let chosen = (save.draft)().product_types;
    let is_full = chosen.len() >= MAX_TYPES;
    let choose = move |name: String| {
        save.update(|draft| set_choice(&mut draft.product_types, &name, MAX_TYPES));
    };
    rsx! {
        div { id: BrandField::Words.id(), tabindex: "-1", class: "space-y-3 outline-none", role: "group", aria_label: "We look for ads about",
            p { class: LABEL, "We look for ads about, up to {MAX_TYPES}" }
            ShowFieldProblem { id: "brand-words-problem", problem }
            if !chosen.is_empty() {
                div { class: "flex flex-wrap gap-2",
                    for name in chosen {
                        ShowChip { key: "{name}", name: name.clone(), is_chosen: true, on_pick: choose }
                    }
                }
            }
            if !is_full {
                ShowOwnType { label: "What we look for", example: "Budget app", on_add: choose }
            }
        }
    }
}
