use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::BrandDetails;
use crate::api::brand_types::Language;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::country_sheet::ShowCountrySheet;
use crate::views::country_words::format_countries;
use crate::views::market::use_market;
use crate::views::own_brands::brand_page::BrandForm;
use crate::views::own_brands::brand_page_words::BrandLine;
use crate::views::own_brands::facts_link::ShowFactsLine;
use crate::views::own_brands::language_box::show_country_saved;
use crate::views::own_brands::language_box::ShowLanguageBox;
use crate::views::own_brands::language_note::ShowLanguageNote;
use crate::views::own_brands::left_out::ShowLeftOutLine;
use crate::views::setup::check_fields::ShowDraftField;
use crate::views::setup::check_fields::ShowLanguageField;
use crate::views::setup::product_types::ShowProductTypes;
use crate::views::setup::search_words::ShowSearchWords;
use crate::views::setup::setup_words::BrandField;

const LINE: &str = "flex w-full cursor-pointer flex-col items-start gap-1 py-4 text-left \
    outline-none focus-visible:ring-2 focus-visible:ring-ring";
const SAVE: &str = "h-12 cursor-pointer rounded-lg bg-primary px-6 text-base font-semibold \
    text-primary-foreground hover:bg-primary/85 disabled:opacity-60";
const CANCEL: &str = "h-12 cursor-pointer rounded-lg px-6 text-base font-semibold \
    text-foreground hover:underline disabled:opacity-60";

#[component]
pub fn ShowBrandLines(form: BrandForm) -> Element {
    let languages = use_api(|| fetch_json::<Vec<Language>>("/languages"));
    let known = languages.read().clone();
    let known = known.and_then(Result::ok).unwrap_or_default();
    let saved = (form.saved)();
    let draft = (form.save.draft)();
    let save = form.save;
    let language = known
        .iter()
        .find(|row| Some(&row.code) == saved.language.as_ref());
    let language = language.map(|row| row.name.clone()).unwrap_or_default();
    rsx! {
        ShowNameLine { form }
        ShowLine { form, line: BrandLine::Voice, value: saved.tone,
            ShowDraftField { id: BrandLine::Voice.field_id(), label: BrandLine::Voice.label(), value: draft.tone, placeholder: "Friendly and practical", is_long: true,
                on_change: move |text| save.update(|draft| draft.tone = text)
            }
        }
        ShowLeftOutLine { form }
        ShowFactsLine { count: saved.facts.format_count() }
        ShowOfferLines { form }
        ShowLine { form, line: BrandLine::Buyers, value: saved.buyers,
            ShowDraftField { id: BrandLine::Buyers.field_id(), label: BrandLine::Buyers.label(), value: draft.buyers, placeholder: "People who make coffee at home",
                on_change: move |text| save.update(|draft| draft.buyers = text)
            }
        }
        ShowPlaceLine { form }
        ShowLine { form, line: BrandLine::Language, value: language.clone(),
            ShowLanguageField { save, known: known.clone() }
        }
        ShowLanguageNote { form, known }
        ShowLanguageBox { form, language }
    }
}

#[component]
fn ShowOfferLines(form: BrandForm) -> Element {
    let saved = (form.saved)();
    let draft = (form.save.draft)();
    let save = form.save;
    let types = saved.product_types.join(", ");
    let detail = if saved.is_service {
        String::new()
    } else {
        types.clone()
    };
    let find = move |field: BrandField| (form.problem)().filter(|found| *found == field);
    rsx! {
        ShowLine { form, line: BrandLine::Offer, value: saved.offer, detail,
            ShowDraftField { id: BrandLine::Offer.field_id(), label: BrandLine::Offer.label(), value: draft.offer, problem: find(BrandField::Offer), is_long: true,
                on_change: move |text| save.update(|draft| draft.offer = text)
            }
            if !saved.is_service {
                ShowProductTypes { save, problem: find(BrandField::Types) }
            }
        }
        if saved.is_service {
            ShowLine { form, line: BrandLine::Words, value: types,
                ShowSearchWords { save, problem: find(BrandField::Words) }
            }
        }
    }
}

#[component]
fn ShowNameLine(form: BrandForm) -> Element {
    let saved = (form.saved)();
    let draft = (form.save.draft)();
    let save = form.save;
    let problem = (form.problem)().filter(|found| *found == BrandField::Name);
    if (form.open)() == Some(BrandLine::Name) {
        return rsx! {
            ShowOpenLine { form,
                ShowDraftField { id: BrandLine::Name.field_id(), label: BrandLine::Name.label(), value: draft.name, problem,
                    on_change: move |text| save.update(|draft| draft.name = text)
                }
            }
        };
    }
    let name = saved.name.clone();
    rsx! {
        button { r#type: "button", id: BrandLine::Name.id(), class: "flex w-full cursor-pointer items-center gap-3 border-b border-border py-4 text-left outline-none focus-visible:ring-2 focus-visible:ring-ring",
            disabled: form.attempt.is_running(), onclick: move |_| form.save_then_show(Some(BrandLine::Name)),
            ShowLogo { details: saved }
            span { class: "min-w-0 flex-1 text-lg font-bold leading-7 text-foreground [overflow-wrap:anywhere]", "{name}" }
            span { class: "shrink-0 text-base font-semibold text-foreground/85", "Change" }
        }
    }
}

#[component]
fn ShowLogo(details: BrandDetails) -> Element {
    let mut is_broken = use_signal(|| false);
    if let Some(logo) = details.logo_url.filter(|_| !is_broken()) {
        return rsx! {
            img { class: "size-10 shrink-0 rounded-lg border border-border bg-white object-contain p-1", src: "{logo}", alt: "", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
        };
    }
    let Some(color) = details.colors.first() else {
        return rsx! {};
    };
    rsx! { span { class: "size-8 shrink-0 rounded-lg border border-border", style: "background-color: {color}", aria_hidden: true } }
}

#[component]
fn ShowOpenLine(form: BrandForm, children: Element) -> Element {
    let is_running = form.attempt.is_running();
    rsx! {
        div { class: "flex flex-col gap-4 border-b border-border py-5",
            {children}
            ShowProblemBox { attempt: form.attempt }
            div { class: "flex gap-1",
                button { r#type: "submit", class: SAVE, disabled: is_running, if is_running { "Saving" } else { "Save" } }
                button { r#type: "button", class: CANCEL, disabled: is_running, onclick: move |_| form.close(), "Cancel" }
            }
        }
    }
}

#[component]
pub fn ShowLine(
    form: BrandForm,
    line: BrandLine,
    value: String,
    #[props(default)] detail: String,
    children: Element,
) -> Element {
    if (form.open)() == Some(line) {
        return rsx! { ShowOpenLine { form, {children} } };
    }
    let is_running = form.attempt.is_running();
    let has_box = line == BrandLine::Language && (form.wanted)().is_some();
    rsx! {
        div { class: if has_box { "" } else { "border-b border-border" },
            button { r#type: "button", id: line.id(), class: LINE, disabled: is_running, onclick: move |_| form.save_then_show(Some(line)),
                span { class: "text-[0.9375rem] leading-5 text-muted-foreground", "{line.label()}" }
                if value.is_empty() {
                    span { class: "text-[1.0625rem] font-semibold leading-6 text-foreground underline underline-offset-4", "{line.empty_text()}" }
                } else {
                    span { class: "text-[1.0625rem] font-semibold leading-6 text-foreground first-letter:uppercase [overflow-wrap:anywhere]", "{value}" }
                }
                if !detail.is_empty() {
                    span { class: "text-[0.9375rem] leading-5 text-muted-foreground", "{detail}" }
                }
            }
        }
    }
}

#[component]
fn ShowPlaceLine(mut form: BrandForm) -> Element {
    let mut is_open = use_signal(|| false);
    let chosen = use_market().list_chosen();
    let value = if chosen.is_empty() {
        "Choose a country".to_string()
    } else {
        format_countries(&chosen)
    };
    rsx! {
        div { class: "border-b border-border",
            button { r#type: "button", class: LINE, onclick: move |_| is_open.set(true),
                span { class: "text-[0.9375rem] leading-5 text-muted-foreground", "Your buyers live in" }
                span { class: "text-[1.0625rem] font-semibold leading-6 text-foreground first-letter:uppercase", "{value}" }
            }
        }
        if is_open() {
            ShowCountrySheet {
                on_close: move |()| is_open.set(false),
                on_save: move |brand: Brand| {
                    is_open.set(false);
                    form.set_language(brand);
                    show_country_saved(&form);
                }
            }
        }
    }
}
