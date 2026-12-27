use dioxus::prelude::*;

use crate::api::brand_types::BrandDetails;
use crate::api::brand_types::Language;
use crate::views::account::fields::FIELD;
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
    #[props(default)] max: Option<usize>,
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
                input { id, name: id, r#type: "text", class: "{FIELD} placeholder:text-muted-foreground", placeholder, maxlength: max, aria_invalid: is_wrong, aria_describedby: "{note}", value: "{value}", oninput: move |event| on_change.call(event.value()) }
            }
            ShowFieldProblem { id: note, problem }
        }
    }
}

#[component]
pub fn ShowBrandHead(details: BrandDetails, on_open: EventHandler<()>) -> Element {
    let mut is_broken = use_signal(|| false);
    let logo = details.logo_url.filter(|_| !is_broken());
    rsx! {
        button { r#type: "button", class: "-mx-2 flex cursor-pointer items-center gap-4 rounded-lg px-2 pb-5 text-left outline-none focus-visible:ring-2 focus-visible:ring-ring", aria_label: "Change the name {details.name}", onclick: move |_| on_open.call(()),
            if let Some(logo) = logo {
                img { class: "size-16 shrink-0 rounded-lg border border-border bg-white object-contain p-2", src: "{logo}", alt: "", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
            }
            span { class: "flex min-w-0 flex-col gap-2",
                span { class: "text-xl font-bold leading-7 text-foreground", "{details.name}" }
                if !details.colors.is_empty() {
                    span { class: "flex gap-2", role: "img", aria_label: "Your colors",
                        for color in details.colors {
                            span { key: "{color}", class: "size-5 rounded-full border border-border", style: "background-color: {color}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ShowLanguageField(save: DraftSave, known: Vec<Language>) -> Element {
    let chosen = (save.draft)().language.unwrap_or_default();
    let change = move |event: FormEvent| {
        let code = Some(event.value()).filter(|code| !code.is_empty());
        save.update(|draft| draft.language = code);
    };
    rsx! {
        div { class: "space-y-2",
            label { r#for: "brand-language", class: LABEL, "Language" }
            select { id: "brand-language", class: "{FIELD}", value: "{chosen}", onchange: change,
                if chosen.is_empty() {
                    option { value: "", selected: true, "Choose a language" }
                }
                for language in known {
                    option { key: "{language.code}", value: "{language.code}", selected: chosen == language.code, "{language.name}" }
                }
            }
        }
    }
}
