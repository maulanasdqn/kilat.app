use dioxus::prelude::*;

use crate::api::brand_types::RivalBrand;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::fields::FIELD;
use crate::views::setup::setup_words::format_rival_detail;
use crate::views::setup::setup_words::set_choice;
use crate::views::setup::setup_words::MAX_RIVALS;

#[component]
pub fn ShowRivalChoices(
    rows: Vec<RivalBrand>,
    chosen: Signal<Vec<String>>,
    is_service: bool,
) -> Element {
    let is_full = chosen.read().len() >= MAX_RIVALS;
    let mut own = use_signal(Vec::<String>::new);
    let mut pick = move |name: String| set_choice(&mut chosen.write(), &name, MAX_RIVALS);
    let add = move |name: String| {
        if !own.peek().contains(&name) {
            own.write().push(name.clone());
            pick(name);
        }
    };
    let own_rows = own()
        .into_iter()
        .filter(|name| !rows.iter().any(|row| row.brand == *name));
    rsx! {
        div { class: "flex flex-col gap-3", role: "group", aria_label: "Brands",
            for row in rows.clone() {
                ShowRivalRow { key: "{row.brand}", name: row.brand.clone(), detail: format_rival_detail(&row, is_service), is_chosen: chosen.read().contains(&row.brand), is_disabled: is_full, on_pick: pick }
            }
            for name in own_rows {
                ShowRivalRow { key: "own-{name}", name: name.clone(), detail: "You added this", is_chosen: chosen.read().contains(&name), is_disabled: is_full, on_pick: pick }
            }
            if is_full {
                p { class: "text-[0.9375rem] text-muted-foreground", "You chose {MAX_RIVALS}. Tap one again to choose another" }
            } else {
                ShowOwnRival { on_add: add }
            }
        }
    }
}

#[component]
fn ShowRivalRow(
    name: String,
    detail: String,
    is_chosen: bool,
    is_disabled: bool,
    on_pick: EventHandler<String>,
) -> Element {
    let look = if is_chosen {
        "border-foreground"
    } else {
        "border-transparent"
    };
    let label = name.clone();
    rsx! {
        button { r#type: "button", class: "motion-press flex w-full cursor-pointer items-center justify-between gap-3 rounded-lg border-2 bg-muted px-4 py-4 text-left {look} disabled:cursor-default disabled:opacity-60",
            aria_pressed: is_chosen, disabled: is_disabled && !is_chosen, onclick: move |_| on_pick.call(name.clone()),
            span { class: "flex min-w-0 flex-col gap-1",
                span { class: "truncate text-[1.0625rem] font-semibold leading-6 text-foreground", "{label}" }
                span { class: "text-[0.9375rem] leading-5 text-muted-foreground", "{detail}" }
            }
            if is_chosen {
                ShowIcon { name: IconName::Check, class: "size-5 shrink-0 text-foreground" }
            }
        }
    }
}

#[component]
fn ShowOwnRival(on_add: EventHandler<String>) -> Element {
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
            input { r#type: "text", class: "{FIELD} min-w-0 flex-1 placeholder:text-muted-foreground", aria_label: "Another name or address", placeholder: "Another name or address", maxlength: 80, value: "{text}",
                oninput: move |event| text.set(event.value()),
                onkeydown: move |event| if event.key() == Key::Enter { event.prevent_default(); add(); },
            }
            if !text.read().trim().is_empty() {
                button { r#type: "button", class: "h-12 shrink-0 cursor-pointer rounded-lg border border-border px-5 text-base font-semibold text-foreground hover:bg-muted", onclick: move |_| add(), "Add" }
            }
        }
    }
}
