use dioxus::prelude::*;

use crate::api::post_types::PostProduct;
use crate::browser::move_to_field;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::ShowProductRow;
use crate::views::create::ShowProductSheet;
use crate::views::create::AREA;
use crate::views::publish::MAIN;
use crate::views::week::chosen::ChosenIdea;

const FIELD: &str = "idea-words";
const LONGEST: u32 = 600;
const EMPTY: &str = "Write what the post says";
const SHEET_TITLES: [&str; 2] = ["Change this idea", "Your own idea"];

fn update_product(
    (mut draft, mut words): (Signal<ChosenIdea>, Signal<String>),
    product: PostProduct,
) {
    let old = draft.peek().format_title();
    draft.write().set_product(product);
    if *words.peek() == old && !draft.peek().is_own() {
        words.set(draft.peek().format_title());
    }
}

fn save_words(
    (mut draft, words): (Signal<ChosenIdea>, Signal<String>),
    attempt: Attempt,
    on_save: EventHandler<ChosenIdea>,
) {
    let text = words.peek().trim().to_string();
    attempt.start(async move {
        if text.is_empty() {
            move_to_field(FIELD);
            return Err(Problem::build(EMPTY, ""));
        }
        draft.write().set_words(&text);
        on_save.call(draft.peek().clone());
        Ok(())
    });
}

#[component]
pub fn ShowIdeaSheet(
    idea: ChosenIdea,
    has_products: bool,
    on_save: EventHandler<ChosenIdea>,
    on_close: EventHandler<()>,
) -> Element {
    let draft = use_signal(|| idea.clone());
    let words = use_signal(|| idea.format_title());
    let mut is_choosing = use_signal(|| false);
    let attempt = use_attempt();
    if is_choosing() {
        return rsx! {
            ShowProductSheet {
                on_choice: move |product| {
                    update_product((draft, words), product);
                    is_choosing.set(false);
                },
                on_close: move |()| is_choosing.set(false),
            }
        };
    }
    let save = move |event: FormEvent| {
        event.prevent_default();
        save_words((draft, words), attempt, on_save);
    };
    let title = SHEET_TITLES[usize::from(idea.is_own())];
    rsx! {
        ShowSheet { label: title, on_close,
            form { class: "flex flex-col gap-5 p-5", novalidate: true, onsubmit: save,
                ShowSheetHead { title, on_close }
                ShowIdeaWords { words, attempt }
                if has_products {
                    ShowIdeaProduct { product: draft.read().product.clone(), on_change: move |()| is_choosing.set(true) }
                }
                ShowProblemBox { attempt }
                button { r#type: "submit", class: MAIN, "Done" }
            }
        }
    }
}

#[component]
fn ShowIdeaProduct(product: Option<PostProduct>, on_change: EventHandler<()>) -> Element {
    let label = if product.is_some() {
        "Change"
    } else {
        "Choose one"
    };
    rsx! {
        div { class: "flex flex-wrap items-center gap-x-4",
            div { class: "min-w-36 flex-1",
                if let Some(product) = product {
                    ShowProductRow { product, is_own: true, is_plain: true }
                } else {
                    p { class: "text-base leading-6 text-muted-foreground", "kilat chooses a product that fits" }
                }
            }
            button { r#type: "button", class: "h-11 shrink-0 cursor-pointer px-1 text-base font-semibold text-foreground hover:underline", aria_label: "Change the product", onclick: move |_| on_change.call(()), "{label}" }
        }
    }
}

#[component]
fn ShowIdeaWords(mut words: Signal<String>, attempt: Attempt) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            label { r#for: FIELD, class: "text-base font-semibold text-foreground", "What the post says" }
            textarea { id: FIELD, class: AREA, maxlength: LONGEST, value: "{words}", oninput: move |event| { words.set(event.value()); attempt.close_problem(); } }
        }
    }
}
