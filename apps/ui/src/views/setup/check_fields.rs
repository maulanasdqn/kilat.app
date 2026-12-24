use dioxus::prelude::*;

use crate::api::brand_types::BrandDetails;
use crate::api::brand_types::Language;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::views::account::fields::FIELD;
use crate::views::country_words::format_countries;
use crate::views::market::use_market;
use crate::views::setup::draft_save::DraftSave;
use crate::views::setup::setup_words::BrandField;

pub const LABEL: &str = "block text-sm font-semibold text-foreground";
const LONG_FIELD: &str = "min-h-24 w-full rounded-lg border border-muted-foreground/60 bg-card px-4 py-3 text-base \
    leading-6 text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

#[component]
pub fn ShowFieldProblem(id: String, problem: Option<BrandField>) -> Element {
    let Some(field) = problem else {
        return rsx! {};
    };
    rsx! {
        p { id, role: "alert", class: "text-sm font-semibold text-destructive", "{field.problem()}" }
    }
}

#[component]
pub fn ShowDraftField(
    id: &'static str,
    label: &'static str,
    value: String,
    #[props(default)] placeholder: &'static str,
    #[props(default)] problem: Option<BrandField>,
    #[props(default)] is_long: bool,
    on_change: EventHandler<String>,
) -> Element {
    let note = format!("{id}-problem");
    let is_wrong = problem.is_some();
    rsx! {
        div { class: "space-y-2",
            label { r#for: id, class: LABEL, "{label}" }
            if is_long {
                textarea { id, name: id, rows: "3", class: LONG_FIELD, aria_invalid: is_wrong, aria_describedby: "{note}", value: "{value}", oninput: move |event| on_change.call(event.value()) }
            } else {
                input { id, name: id, r#type: "text", class: "{FIELD} placeholder:text-muted-foreground", placeholder, aria_invalid: is_wrong, aria_describedby: "{note}", value: "{value}", oninput: move |event| on_change.call(event.value()) }
            }
            ShowFieldProblem { id: note, problem }
        }
    }
}

#[component]
pub fn ShowBrandLook(details: BrandDetails) -> Element {
    let mut is_broken = use_signal(|| false);
    let logo = details.logo_url.filter(|_| !is_broken());
    if logo.is_none() && details.colors.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "flex items-center gap-4",
            if let Some(logo) = logo {
                img { class: "size-16 rounded-lg border border-border bg-white object-contain p-2", src: "{logo}", alt: "Your logo", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
            }
            div { class: "flex gap-2", role: "img", aria_label: "Your colors",
                for color in details.colors {
                    span { key: "{color}", class: "size-8 rounded-md border border-border", style: "background-color: {color}" }
                }
            }
        }
    }
}

#[component]
pub fn ShowCountryField(is_open: Signal<bool>) -> Element {
    let chosen = use_market().list_chosen();
    rsx! {
        div { class: "space-y-2",
            span { id: "brand-countries", class: LABEL, "Where your buyers live" }
            button { r#type: "button", class: "{FIELD} flex cursor-pointer items-center justify-between gap-3 text-left", aria_describedby: "brand-countries", onclick: move |_| is_open.set(true),
                span { class: "truncate first-letter:uppercase", "{format_countries(&chosen)}" }
                span { class: "shrink-0 text-sm font-semibold", "Change" }
            }
        }
    }
}

#[component]
pub fn ShowLanguageField(save: DraftSave) -> Element {
    let languages = use_api(|| fetch_json::<Vec<Language>>("/languages"));
    let known = match &*languages.read() {
        Some(Ok(known)) => known.clone(),
        _ => Vec::new(),
    };
    let chosen = (save.draft)().language.unwrap_or_default();
    let change = move |event: FormEvent| {
        let code = Some(event.value()).filter(|code| !code.is_empty());
        save.change(|draft| draft.language = code);
    };
    rsx! {
        div { class: "space-y-2",
            label { r#for: "brand-language", class: LABEL, "Language of your ads" }
            select { id: "brand-language", class: "{FIELD}", value: "{chosen}", onchange: change,
                option { value: "", selected: chosen.is_empty(), "Choose a language" }
                for language in known {
                    option { key: "{language.code}", value: "{language.code}", selected: chosen == language.code, "{language.name}" }
                }
            }
        }
    }
}
