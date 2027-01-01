use dioxus::prelude::*;

use crate::api::company_list::add_companies;
use crate::api::company_list::CompanyWords;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::projects::desk::use_desk;
use crate::views::publish::MAIN;

use super::company_row::format_companies;
use super::company_row::format_progress;
use super::company_row::format_ready;
use super::company_row::CompanyRow;
use super::found_row::ShowFoundRow;
use super::CompanyRows;
use super::BODY;
use super::LINE;
use super::TITLE;

fn format_added(count: usize) -> String {
    let verb = if count == 1 { "is" } else { "are" };
    format!("{} {verb} on your board", format_companies(count))
}

fn list_chosen(rows: &[CompanyRow]) -> Vec<CompanyWords> {
    rows.iter().filter_map(CompanyRow::build_words).collect()
}

#[component]
pub fn ShowFoundList(rows: CompanyRows, on_again: EventHandler<usize>) -> Element {
    let (desk, attempt, toasts) = (use_desk(), use_attempt(), use_toasts());
    let project = desk.get_project();
    let id = project.id.clone();
    let count = list_chosen(&rows.read()).len();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let id = id.clone();
        attempt.start(async move {
            let companies = list_chosen(&rows.peek());
            let cards = add_companies(&id, &companies).await?;
            toasts.show(IconName::CircleCheck, format_added(cards.len()));
            for card in cards {
                desk.save_card(card);
            }
            desk.close();
            Ok(())
        });
    };
    let label = match count {
        0 => format!("Add to {}", project.name),
        _ => format!("Add {} to {}", format_companies(count), project.name),
    };
    let names = (project.name, project.short_name);
    rsx! {
        form { class: BODY, onsubmit: save,
            div { class: "flex flex-col gap-1", role: "status",
                h2 { class: TITLE, "{format_ready(&rows.read())}" }
                p { class: LINE, "{format_progress(&rows.read())}" }
            }
            ShowFoundRows { rows, names, on_again }
            ShowProblemBox { attempt }
            div { class: "flex flex-col gap-3",
                button { r#type: "submit", class: MAIN, disabled: attempt.is_running() || count == 0, "{label}" }
                p { class: "text-center text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "kilat sends nothing" }
            }
        }
    }
}

#[component]
fn ShowFoundRows(
    rows: CompanyRows,
    names: (String, String),
    on_again: EventHandler<usize>,
) -> Element {
    rsx! {
        ul { class: "flex flex-col divide-y divide-border",
            for (place, row) in rows.read().iter().cloned().enumerate() {
                li { key: "{row.website}", class: "flex items-start gap-3 py-4",
                    ShowFoundRow { rows, place, row, names: names.clone(), on_again }
                }
            }
        }
    }
}
