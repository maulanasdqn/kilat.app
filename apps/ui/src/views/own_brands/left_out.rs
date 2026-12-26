use dioxus::prelude::*;

use crate::views::own_brands::brand_lines::ShowLine;
use crate::views::own_brands::brand_page::BrandForm;
use crate::views::own_brands::brand_page_words::BrandLine;
use crate::views::setup::check_fields::ShowDraftField;

fn split_left_out(text: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    text.split(',').map(str::to_string).collect()
}

fn format_left_out(draft: &[String], saved: &[String]) -> String {
    if draft == saved {
        return saved.join(", ");
    }
    draft.join(",")
}

#[component]
pub fn ShowLeftOutLine(form: BrandForm) -> Element {
    let saved = (form.saved)().left_out;
    let draft = (form.save.draft)().left_out;
    let line = BrandLine::LeftOut;
    let save = form.save;
    rsx! {
        ShowLine { form, line, value: saved.join(", "),
            ShowDraftField { id: line.field_id(), label: line.label(), value: format_left_out(&draft, &saved), is_long: true,
                on_change: move |text: String| save.update(|draft| draft.left_out = split_left_out(&text))
            }
            p { class: "text-base leading-6 text-muted-foreground", "Words and subjects, with a comma between them. kilat keeps them out of your posts and ideas, and hides questions about them" }
        }
    }
}

#[cfg(test)]
#[path = "left_out_tests.rs"]
mod tests;
