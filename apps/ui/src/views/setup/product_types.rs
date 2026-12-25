use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::fields::FIELD;
use crate::views::setup::check_fields::ShowFieldProblem;
use crate::views::setup::check_fields::LABEL;
use crate::views::setup::draft_save::DraftSave;
use crate::views::setup::setup_words::list_type_choices;
use crate::views::setup::setup_words::set_choice;
use crate::views::setup::setup_words::BrandField;
use crate::views::setup::setup_words::MAX_TYPES;

#[component]
pub fn ShowChip(
    name: String,
    is_chosen: bool,
    #[props(default)] is_disabled: bool,
    on_pick: EventHandler<String>,
) -> Element {
    let look = if is_chosen {
        "border-primary bg-primary text-primary-foreground"
    } else {
        "border-border text-foreground hover:bg-muted"
    };
    let label = name.clone();
    rsx! {
        button { r#type: "button", class: "motion-press inline-flex min-h-11 cursor-pointer items-center gap-2 rounded-lg border px-4 text-left text-base font-semibold {look} disabled:cursor-default disabled:opacity-60",
            aria_pressed: is_chosen, disabled: is_disabled && !is_chosen, onclick: move |_| on_pick.call(name.clone()),
            if is_chosen { ShowIcon { name: IconName::Check, class: "size-4" } }
            "{label}"
        }
    }
}

#[component]
pub fn ShowProductTypes(save: DraftSave, problem: Option<BrandField>) -> Element {
    let known = use_api(|| fetch_json::<Vec<String>>("/brand/types"));
    let known = match &*known.read() {
        Some(Ok(names)) => names.clone(),
        _ => Vec::new(),
    };
    let chosen = (save.draft)().product_types;
    let is_full = chosen.len() >= MAX_TYPES;
    let pick = move |name: String| {
        save.update(|draft| set_choice(&mut draft.product_types, &name, MAX_TYPES));
    };
    rsx! {
        div { id: BrandField::Types.id(), tabindex: "-1", class: "space-y-3 outline-none", role: "group", aria_label: "Type of product",
            p { class: LABEL, "Type of product, up to {MAX_TYPES}" }
            ShowFieldProblem { id: "brand-types-problem", problem }
            div { class: "flex flex-wrap gap-2",
                for name in list_type_choices(&chosen, &known) {
                    ShowChip { key: "{name}", name: name.clone(), is_chosen: chosen.contains(&name), is_disabled: is_full, on_pick: pick }
                }
            }
            if !is_full {
                ShowOwnType { label: "Another type of product", example: "Another type", on_add: pick }
            }
        }
    }
}

#[component]
pub fn ShowOwnType(
    label: &'static str,
    example: &'static str,
    on_add: EventHandler<String>,
) -> Element {
    let mut text = use_signal(String::new);
    let mut add = move || {
        let name = text().trim().to_string();
        if !name.is_empty() {
            on_add.call(name);
            text.set(String::new());
        }
    };
    rsx! {
        div { class: "flex gap-2",
            input { r#type: "text", class: "{FIELD} min-w-0 flex-1 placeholder:text-muted-foreground", aria_label: label, placeholder: example, value: "{text}",
                oninput: move |event| text.set(event.value()),
                onblur: move |_| add(),
                onkeydown: move |event| if event.key() == Key::Enter { event.prevent_default(); add(); },
            }
            button { r#type: "button", class: "h-12 shrink-0 cursor-pointer rounded-lg border border-border px-5 text-base font-semibold text-foreground hover:bg-muted", onclick: move |_| add(), "Add" }
        }
    }
}
