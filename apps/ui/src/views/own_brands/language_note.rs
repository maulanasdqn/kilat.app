use dioxus::prelude::*;

use crate::api::brand_types::BrandDetails;
use crate::api::brand_types::Language;
use crate::views::own_brands::brand_page::BrandForm;
use crate::views::own_brands::brand_page_words::BrandLine;

const ADD: &str = "min-h-11 w-fit cursor-pointer text-left text-base font-semibold \
    text-foreground underline-offset-4 hover:underline disabled:opacity-60";

pub fn find_old_language(
    old: Option<String>,
    (before, after): (&BrandDetails, &BrandDetails),
) -> Option<String> {
    if before.left_out != after.left_out {
        return None;
    }
    let first = old.or_else(|| before.language.clone())?;
    (Some(&first) != after.language.as_ref()).then_some(first)
}

fn find_name(known: &[Language], code: Option<&String>) -> Option<String> {
    let found = known.iter().find(|row| Some(&row.code) == code)?;
    Some(found.name.clone())
}

#[component]
pub fn ShowLanguageNote(form: BrandForm, known: Vec<Language>) -> Element {
    let saved = (form.saved)();
    let old = (form.old_language)();
    let is_hidden = matches!(
        (form.open)(),
        Some(BrandLine::Language | BrandLine::LeftOut)
    );
    let names = find_name(&known, old.as_ref()).zip(find_name(&known, saved.language.as_ref()));
    let Some((old, new)) = names.filter(|_| !is_hidden && (form.wanted)().is_none()) else {
        return rsx! {};
    };
    rsx! {
        div { class: "my-4 flex flex-col gap-1 rounded-lg bg-muted p-4",
            p { role: "status", class: "text-[1.0625rem] font-semibold leading-6 text-foreground", "Saved. kilat writes in {new}" }
            if !saved.left_out.is_empty() {
                p { class: "text-[0.9375rem] leading-[1.375rem] text-foreground/85", "Your words in “You leave out” are in {old}. Add the {new} words" }
                button { r#type: "button", class: ADD, disabled: form.attempt.is_running(), onclick: move |_| form.save_then_show(Some(BrandLine::LeftOut)), "Add words" }
            }
        }
    }
}

#[cfg(test)]
#[path = "language_note_tests.rs"]
mod tests;
