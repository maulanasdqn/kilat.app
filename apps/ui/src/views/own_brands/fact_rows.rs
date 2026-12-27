use dioxus::prelude::*;

use crate::api::brand_types::BrandFacts;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::fields::FIELD;
use crate::views::own_brands::fact_words::FactKey;
use crate::views::own_brands::fact_words::LONGEST_WAY;
use crate::views::own_brands::fact_words::WAYS;

pub const HINT: &str = "Your posts can end with this";
const CHIP: &str = "min-h-11 cursor-pointer rounded-lg border px-4 text-base font-semibold \
    outline-none focus-visible:ring-2 focus-visible:ring-ring";
const CHOSEN: &str = "border-primary bg-primary text-primary-foreground";
const FREE: &str = "border-foreground/40 text-foreground hover:bg-muted";
const CROSS: &str = "grid size-11 shrink-0 cursor-pointer place-items-center rounded-lg \
    text-foreground/85 outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring";

#[component]
pub fn ShowFactRow(
    fact: String,
    on_remove: EventHandler<()>,
    #[props(default)] children: Element,
) -> Element {
    rsx! {
        li { class: "flex flex-col gap-2 border-b border-border py-2",
            div { class: "flex items-center gap-3",
                span { class: "min-w-0 flex-1 py-1 text-base leading-6 text-foreground [overflow-wrap:anywhere]", "{fact}" }
                button { r#type: "button", class: CROSS, aria_label: "Remove: {fact}", onclick: move |_| on_remove.call(()),
                    ShowIcon { name: IconName::X, class: "size-5" }
                }
            }
            {children}
        }
    }
}

#[component]
pub fn ShowFoundFacts(
    facts: BrandFacts,
    is_told: bool,
    on_remove: EventHandler<FactKey>,
) -> Element {
    let rows = facts.list_rows();
    if rows.is_empty() {
        return rsx! {};
    }
    let title = if is_told {
        "Facts for your posts"
    } else {
        "Facts from your website"
    };
    rsx! {
        section { class: "flex flex-col gap-1 pt-6", aria_label: title,
            h2 { id: "found-facts", tabindex: "-1", class: "text-base font-semibold leading-6 text-foreground outline-none", "{title}" }
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "Your posts can use these. Remove what is not true" }
            ul { class: "flex flex-col",
                for (key, fact) in rows {
                    ShowFactRow { key: "{fact}", fact, on_remove: move |()| on_remove.call(key) }
                }
            }
        }
    }
}

fn find_look(is_chosen: bool) -> &'static str {
    if is_chosen {
        CHOSEN
    } else {
        FREE
    }
}

#[component]
pub fn ShowWayChoice(way: Signal<String>) -> Element {
    let mut is_own = use_signal(|| false);
    let has_way = |text: &str| way.read().as_str() == text;
    let is_known = WAYS.iter().any(|(_, text)| has_way(text));
    let is_typed = is_own() || (!is_known && !way.read().is_empty());
    let mut choose = move |text: &str| {
        let is_same = *way.peek() == text;
        is_own.set(false);
        way.set(if is_same {
            String::new()
        } else {
            text.to_string()
        });
    };
    let mut open_field = move || {
        way.set(String::new());
        is_own.set(!is_typed);
    };
    rsx! {
        fieldset { class: "flex flex-col gap-2",
            legend { class: "mb-2 block text-sm font-semibold text-foreground", "How do people buy from you?" }
            div { class: "flex flex-wrap gap-2",
                for (label, text) in WAYS {
                    button { key: "{label}", r#type: "button", class: "{CHIP} {find_look(has_way(text))}", aria_pressed: has_way(text), onclick: move |_| choose(text), "{label}" }
                }
                button { r#type: "button", class: "{CHIP} {find_look(is_typed)}", aria_pressed: is_typed, onclick: move |_| open_field(), "Something else" }
            }
            if is_typed {
                ShowOwnWay { way }
            }
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{HINT}" }
        }
    }
}

#[component]
fn ShowOwnWay(way: Signal<String>) -> Element {
    rsx! {
        input { id: "own-way", name: "own-way", r#type: "text", maxlength: LONGEST_WAY, class: "{FIELD} placeholder:text-muted-foreground", aria_label: "How people buy", placeholder: "Order on the phone", value: "{way}",
            onmounted: move |event| async move { let _ = event.set_focus(true).await; },
            oninput: move |event| way.set(event.value()) }
    }
}
