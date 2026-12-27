use dioxus::prelude::*;

use crate::api::brand_types::Language;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::views::country_words::format_countries;
use crate::views::market::use_market;
use crate::views::own_brands::brand_page::move_focus;
use crate::views::own_brands::ShowFoundFacts;
use crate::views::setup::check::CheckState;
use crate::views::setup::check_fields::ShowBrandHead;
use crate::views::setup::check_fields::ShowDraftField;
use crate::views::setup::check_fields::ShowLanguageField;
use crate::views::setup::check_lines::CheckLine;
use crate::views::setup::check_lines::ShowCheckLine;
use crate::views::setup::draft_save::DraftSave;
use crate::views::setup::product_types::ShowProductTypes;
use crate::views::setup::search_words::ShowSearchWords;
use crate::views::setup::setup_words::format_voice;
use crate::views::setup::setup_words::BrandField;

#[component]
fn ShowCloseLine(check: CheckState) -> Element {
    rsx! {
        button { r#type: "button", class: "h-11 cursor-pointer self-start rounded-lg border border-border px-5 text-base font-semibold text-foreground hover:bg-muted", onclick: move |_| check.open.set(None), "Done" }
    }
}

#[component]
pub fn ShowNameFact(save: DraftSave, check: CheckState) -> Element {
    let draft = (save.draft)();
    let is_open = (check.open)() == Some(CheckLine::Name) || draft.name.is_empty();
    if !is_open {
        return rsx! {
            ShowBrandHead { details: draft, on_open: move |()| check.open.set(Some(CheckLine::Name)) }
            div { class: "border-b border-border" }
        };
    }
    rsx! {
        div { class: "flex flex-col gap-5 border-b border-border pb-5",
            ShowDraftField { id: BrandField::Name.id(), label: "Brand name", value: draft.name, problem: check.find_problem(BrandField::Name),
                on_change: move |text| save.update(|draft| draft.name = text)
            }
            ShowCloseLine { check }
        }
    }
}

#[component]
pub fn ShowBrandFacts(save: DraftSave, check: CheckState, is_known: bool) -> Element {
    let draft = (save.draft)();
    let chosen = use_market().list_chosen();
    let places = if chosen.is_empty() {
        String::new()
    } else {
        format_countries(&chosen)
    };
    let types = if draft.is_service {
        String::new()
    } else {
        draft.product_types.join(", ")
    };
    let open = (check.open)();
    let has_buyers = is_known || !draft.buyers.is_empty() || open == Some(CheckLine::Buyers);
    rsx! {
        ShowCheckLine { label: "You sell", value: draft.offer.clone(), detail: types, is_open: open == Some(CheckLine::Sell), on_open: move |()| check.open.set(Some(CheckLine::Sell)),
            ShowDraftField { id: BrandField::Offer.id(), label: "You sell", value: draft.offer.clone(), problem: check.find_problem(BrandField::Offer), is_long: true,
                on_change: move |text| save.update(|draft| draft.offer = text)
            }
            if !draft.is_service {
                ShowProductTypes { save, problem: check.find_problem(BrandField::Types) }
            }
            ShowCloseLine { check }
        }
        if draft.is_service {
            ShowWordsFact { save, check }
        }
        if has_buyers {
            ShowCheckLine { label: "To", value: draft.buyers.clone(), is_open: open == Some(CheckLine::Buyers), on_open: move |()| check.open.set(Some(CheckLine::Buyers)),
                ShowDraftField { id: "brand-buyers", label: "To", value: draft.buyers.clone(), placeholder: "People who make coffee at home",
                    on_change: move |text| save.update(|draft| draft.buyers = text)
                }
                ShowCloseLine { check }
            }
        }
        ShowCheckLine { label: "Your buyers live in", value: places, empty: "Choose a country", problem: check.find_problem(BrandField::Country), on_open: move |()| check.is_country_open.set(true) }
        ShowVoiceFact { save, check }
    }
}

#[component]
fn ShowVoiceFact(save: DraftSave, check: CheckState) -> Element {
    let languages = use_api(|| fetch_json::<Vec<Language>>("/languages"));
    let known = match &*languages.read() {
        Some(Ok(known)) => known.clone(),
        _ => Vec::new(),
    };
    let draft = (save.draft)();
    let mut names = known.iter();
    let language = names.find(|row| Some(&row.code) == draft.language.as_ref());
    let value = format_voice(&draft.tone, language.map(|row| row.name.as_str()));
    let label = if draft.tone.is_empty() {
        "You write in"
    } else {
        "You sound"
    };
    rsx! {
        ShowCheckLine { label, value, empty: "Choose a language", is_open: (check.open)() == Some(CheckLine::Voice), on_open: move |()| check.open.set(Some(CheckLine::Voice)),
            ShowDraftField { id: "brand-tone", label: "You sound", value: draft.tone.clone(), placeholder: "Friendly and practical",
                on_change: move |text| save.update(|draft| draft.tone = text)
            }
            ShowLanguageField { save, known: known.clone() }
            ShowCloseLine { check }
        }
    }
}

#[component]
fn ShowWordsFact(save: DraftSave, check: CheckState) -> Element {
    let words = (save.draft)().product_types.join(", ");
    rsx! {
        ShowCheckLine { label: "We look for ads about", value: words, is_open: (check.open)() == Some(CheckLine::Words), on_open: move |()| check.open.set(Some(CheckLine::Words)),
            ShowSearchWords { save, problem: check.find_problem(BrandField::Words) }
            ShowCloseLine { check }
        }
    }
}

#[component]
pub fn ShowSiteFacts(save: DraftSave) -> Element {
    let draft = (save.draft)();
    let remove = move |key| {
        save.update(|draft| draft.facts.remove(key));
        move_focus("found-facts");
    };
    rsx! { ShowFoundFacts { facts: draft.facts, is_told: draft.website.is_none(), on_remove: remove } }
}
